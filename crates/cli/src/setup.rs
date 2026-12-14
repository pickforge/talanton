//! Set up local hooks without invoking an agent or a package manager.
mod receipt;
pub(crate) use receipt::removals;

use std::{
    env, fs,
    io::{self, IsTerminal, Read, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use clap::{Args, ValueEnum};
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};
use tempfile::NamedTempFile;

#[derive(Args)]
pub struct Options {
    /// Select one or more agents, separated by commas. Omit to choose interactively.
    #[arg(
        long,
        alias = "agent",
        value_enum,
        value_delimiter = ',',
        conflicts_with = "all"
    )]
    harness: Vec<Agent>,
    /// Configure every supported agent.
    #[arg(long)]
    all: bool,
    /// Show the plan without creating files or directories.
    #[arg(long, alias = "print")]
    dry_run: bool,
    /// Use this home directory instead of the current user's configuration paths.
    #[arg(long, value_name = "DIR")]
    home: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Agent {
    Claude,
    Codex,
    Cursor,
    Grok,
    Pi,
    Omp,
    Opencode,
}

impl Agent {
    fn name(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Cursor => "cursor",
            Self::Grok => "grok",
            Self::Pi => "pi",
            Self::Omp => "omp",
            Self::Opencode => "opencode",
        }
    }

    fn path(self, home: &Path, use_env: bool) -> PathBuf {
        if self == Agent::Opencode
            && use_env
            && let Some(dir) = env::var_os("OPENCODE_CONFIG_DIR").filter(|d| !d.is_empty())
        {
            return PathBuf::from(dir).join("plugins/talanton.js");
        }
        let (key, base, file) = match self {
            Self::Claude => ("CLAUDE_CONFIG_DIR", ".claude", "settings.json"),
            Self::Codex => ("CODEX_HOME", ".codex", "hooks.json"),
            Self::Cursor => ("", ".cursor", "hooks.json"),
            Self::Grok => ("", ".grok", "hooks/talanton.json"),
            Self::Pi => ("PI_CODING_AGENT_DIR", ".pi/agent", "extensions/talanton.ts"),
            Self::Omp => ("", ".omp/agent", "extensions/talanton.ts"),
            Self::Opencode => ("XDG_CONFIG_HOME", ".config", "opencode/plugins/talanton.js"),
        };
        let dir = if use_env && !key.is_empty() {
            env::var_os(key)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .filter(|dir| key != "XDG_CONFIG_HOME" || dir.is_absolute())
        } else {
            None
        };
        dir.unwrap_or_else(|| home.join(base)).join(file)
    }
}

fn choose(options: &Options) -> Result<Vec<Agent>> {
    let all = Agent::value_variants();
    if options.all {
        return Ok(all.to_vec());
    }
    if !options.harness.is_empty() {
        return Ok(options.harness.clone());
    }
    ensure!(
        io::stdin().is_terminal(),
        "choose agents with --harness claude,codex or use --all"
    );
    let names = all.iter().map(|a| a.name()).collect::<Vec<_>>().join(", ");
    eprint!("Agents ({names}). Enter names separated by commas, all, or none: ");
    io::stderr().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    parse_selection(&line)
}

fn parse_selection(line: &str) -> Result<Vec<Agent>> {
    match line.trim() {
        "all" => Ok(Agent::value_variants().to_vec()),
        "" | "none" => Ok(Vec::new()),
        list => list
            .split(',')
            .map(|s| Agent::from_str(s.trim(), true).map_err(anyhow::Error::msg))
            .collect(),
    }
}

fn read(path: &Path) -> Result<Option<String>> {
    match fs::symlink_metadata(path) {
        Ok(meta) => ensure!(meta.is_file(), "expected a regular file"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    Ok(Some(fs::read_to_string(path)?))
}

// References can be symlinks. Never follow a symlink when replacing a file.
fn reference(path: &Path) -> Result<Option<String>> {
    match fs::metadata(path) {
        Ok(meta) => ensure!(meta.is_file(), "expected a regular file"),
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    Ok(Some(fs::read_to_string(path)?))
}

fn json_config(text: Option<&str>) -> Result<Value> {
    let config: Value = serde_json::from_str(text.unwrap_or("{}"))?;
    ensure!(config.is_object(), "expected a JSON object");
    if let Some(hooks) = config.get("hooks") {
        ensure!(hooks.is_object(), "expected an object at hooks");
    }
    Ok(config)
}

fn has_command(entries: &[Value], agent: Agent) -> bool {
    let cmd = format!("talanton hook {}", agent.name());
    let legacy = format!("pickcheck hook {}", agent.name());
    let matches = |hook: &Value| hook["command"] == cmd || hook["command"] == legacy;
    entries.iter().any(|item| {
        matches(item)
            || item["hooks"]
                .as_array()
                .is_some_and(|hooks| hooks.iter().any(matches))
    })
}

fn events(agent: Agent) -> [(&'static str, Option<&'static str>); 2] {
    match agent {
        Agent::Cursor => [("afterFileEdit", None), ("stop", None)],
        Agent::Claude => [
            ("PostToolUse", Some("Edit|Write|MultiEdit")),
            ("Stop", None),
        ],
        Agent::Codex => [
            ("PostToolUse", Some("apply_patch|Edit|Write")),
            ("Stop", None),
        ],
        Agent::Grok => [
            (
                "post_tool_use",
                Some("edit|write|apply_patch|Edit|Write|MultiEdit|search_replace"),
            ),
            ("stop", None),
        ],
        _ => unreachable!("extension agents do not use JSON hooks"),
    }
}

fn entry(agent: Agent, event: &str, matcher: Option<&str>) -> Value {
    let command = format!("talanton hook {}", agent.name());
    if agent == Agent::Cursor {
        return if event == "stop" {
            json!({"command":command, "loop_limit":3})
        } else {
            json!({"command":command})
        };
    }
    let mut group = json!({"hooks":[{"type":"command", "command":command}]});
    if let Some(pattern) = matcher {
        group["matcher"] = json!(pattern);
    }
    group
}

// Leave settings outside the hooks object byte-for-byte intact.
fn render_config(original: Option<&str>, config: &Value, add_version: bool) -> Result<String> {
    #[derive(Deserialize)]
    struct Settings<'a> {
        #[serde(borrow)]
        hooks: Option<&'a RawValue>,
    }
    let Some(text) = original else {
        return Ok(serde_json::to_string_pretty(config)? + "\n");
    };
    let settings: Settings = serde_json::from_str(text)?;
    let mut updated = text.to_owned();
    let hooks = serde_json::to_string_pretty(&config["hooks"])?.replace('\n', "\n  ");
    if let Some(raw) = settings.hooks {
        // RawValue borrows this exact JSON span from the original input.
        let start = raw.get().as_ptr() as usize - text.as_ptr() as usize;
        updated.replace_range(start..start + raw.get().len(), &hooks);
    } else {
        let end = text.rfind('}').context("expected an object")?;
        let before = text[..end].trim_end();
        let comma = if before.ends_with('{') { "" } else { "," };
        updated.replace_range(
            before.len()..end,
            &format!("{comma}\n  \"hooks\": {hooks}\n"),
        );
    }
    if add_version {
        updated.insert_str(
            updated.find('{').context("expected an object")? + 1,
            "\n  \"version\": 1,",
        );
    }
    ensure!(
        json_config(Some(&updated))? == *config,
        "unexpected configuration change"
    );
    Ok(updated)
}

fn upgrade_codex(entries: &mut [Value]) {
    let legacy = json!({"matcher":"Edit|Write|MultiEdit","hooks":[{"type":"command","command":"pickcheck hook codex"}]});
    for item in entries {
        if item == &legacy {
            item["matcher"] = json!("apply_patch|Edit|Write|MultiEdit");
        }
    }
}

fn event_name<'a>(agent: Agent, event: &'a str, hooks: &Value) -> &'a str {
    match (agent, event) {
        (Agent::Grok, "post_tool_use") if hooks.get("PostToolUse").is_some() => "PostToolUse",
        (Agent::Grok, "stop") if hooks.get("Stop").is_some() => "Stop",
        _ => event,
    }
}

fn merge(agent: Agent, original: Option<&str>) -> Result<Option<String>> {
    let mut config = json_config(original)?;
    let before = config.clone();
    if agent == Agent::Cursor {
        ensure!(
            config.get("version").is_none() || config["version"] == 1,
            "expected Cursor hooks version 1"
        );
        config["version"] = json!(1);
    }
    for (event, matcher) in events(agent) {
        let hooks = &mut config["hooks"];
        let event = event_name(agent, event, hooks);
        if hooks.get(event).is_none() {
            hooks[event] = json!([]);
        }
        let entries = hooks[event]
            .as_array_mut()
            .with_context(|| format!("expected an array at hooks.{event}"))?;
        if agent == Agent::Codex && event == "PostToolUse" {
            upgrade_codex(entries);
        }
        if !has_command(entries, agent) {
            entries.push(entry(agent, event, matcher));
        }
    }
    if config == before {
        return Ok(None);
    }
    let add_version = agent == Agent::Cursor && before.get("version").is_none();
    render_config(original, &config, add_version).map(Some)
}

fn plugin_header(body: &str) -> String {
    let hash = crate::native::hash(body.as_bytes());
    format!("// Talanton setup SHA-256: {hash}")
}

fn plugin(agent: Agent, original: Option<&str>) -> Result<Option<String>> {
    let adapter = match agent {
        Agent::Pi | Agent::Omp => include_str!("setup/pi.ts"),
        Agent::Opencode => include_str!("setup/opencode.js"),
        _ => unreachable!(),
    };
    let body = format!("{}\n{adapter}", include_str!("setup/gate.js"));
    let content = format!("{}\n{body}", plugin_header(&body));
    if let Some(text) = original {
        if text == content {
            return Ok(None);
        }
        let owned = text
            .split_once('\n')
            .is_some_and(|(header, body)| header == plugin_header(body));
        ensure!(
            owned,
            "plugin differs from the generated file. Review it before running setup"
        );
    }
    Ok(Some(content))
}

pub(crate) struct Change {
    pub(crate) path: PathBuf,
    original: Option<String>,
    content: String,
}

impl Change {
    pub(crate) fn apply(&self) -> Result<()> {
        let parent = self.path.parent().context("missing parent directory")?;
        fs::create_dir_all(parent)?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        tmp.write_all(self.content.as_bytes())?;
        tmp.as_file().sync_all()?;
        if let Some(original) = &self.original {
            let mut current = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&self.path)?;
            match current.try_lock() {
                Ok(()) => {}
                Err(fs::TryLockError::WouldBlock) => {
                    anyhow::bail!("configuration in use. Run setup again")
                }
                Err(fs::TryLockError::Error(e)) => {
                    return Err(e).context("cannot lock configuration");
                }
            }
            let permissions = current.metadata()?.permissions();
            ensure!(!permissions.readonly(), "configuration is read-only");
            tmp.as_file().set_permissions(permissions)?;
            let mut actual = String::new();
            current.read_to_string(&mut actual)?;
            let target = fs::symlink_metadata(&self.path)?;
            ensure!(
                target.is_file() && actual == *original,
                "file changed during setup. Run setup again"
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let opened = current.metadata()?;
                ensure!(
                    (opened.dev(), opened.ino()) == (target.dev(), target.ino()),
                    "file changed during setup. Run setup again"
                );
            }
            // Windows may refuse to replace a file with an open handle.
            #[cfg(windows)]
            drop(current);
            tmp.persist(&self.path)?;
        } else {
            tmp.persist_noclobber(&self.path)?;
        }
        Ok(())
    }
}

fn existing_gate(agent: Agent, path: &Path) -> Result<bool> {
    let Some(text) = reference(path).with_context(|| format!("cannot read {}", path.display()))?
    else {
        return Ok(false);
    };
    let config = match json_config(Some(&text)) {
        Ok(config) => config,
        Err(_) if agent == Agent::Claude => return Ok(false),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("invalid configuration in {}", path.display()));
        }
    };
    let hooks = &config["hooks"];
    let has = |name: &str| {
        hooks[name]
            .as_array()
            .is_some_and(|entries| has_command(entries, agent))
    };
    Ok(match agent {
        Agent::Grok => (has("post_tool_use") || has("PostToolUse")) && (has("stop") || has("Stop")),
        _ => events(agent).iter().all(|(name, _)| has(name)),
    })
}

fn check_extension(agent: Agent, path: &Path) -> Result<()> {
    let base = path
        .parent()
        .and_then(Path::parent)
        .context("missing plugin directory")?;
    let settings: &[&str] = match agent {
        Agent::Pi => &["settings.json", "extensions/pickcheck.ts"],
        Agent::Omp => &[
            "settings.json",
            "extensions/pickcheck.ts",
            "../plugins/package.json",
            "../plugins/omp-plugins.lock.json",
            "plugins/package.json",
        ],
        Agent::Opencode => &[
            "opencode.json",
            "opencode.jsonc",
            "plugins/pickcheck.js",
            "plugins/pickcheck.ts",
        ],
        _ => return Ok(()),
    };
    for name in settings {
        let file = if let Some(rel) = name.strip_prefix("../") {
            base.parent().context("missing OMP directory")?.join(rel)
        } else {
            base.join(name)
        };
        if let Some(text) =
            reference(&file).with_context(|| format!("cannot check {}", file.display()))?
        {
            ensure!(
                !name.contains("pickcheck.")
                    && !text.contains("@pickforge/complexity-gate")
                    && !text.contains("@pickforge/pickcheck")
                    && !text.contains("@pickforge/talanton"),
                "existing PickCheck or Talanton plugin in {}. Check it before enabling another copy",
                file.display()
            );
        }
    }
    Ok(())
}

fn plan(agent: Agent, path: &Path) -> Result<Option<Change>> {
    check_extension(agent, path)?;
    let original = read(path)?;
    let content = match agent {
        Agent::Pi | Agent::Omp | Agent::Opencode => plugin(agent, original.as_deref())?,
        _ => merge(agent, original.as_deref())?,
    };
    if original.is_some() && content.is_some() {
        ensure!(
            !fs::metadata(path)?.permissions().readonly(),
            "configuration is read-only"
        );
    }
    Ok(content.map(|content| Change {
        path: path.to_owned(),
        original,
        content,
    }))
}

pub fn run(options: Options) -> Result<u8> {
    let selected = choose(&options)?;
    let use_env = options.home.is_none();
    let home = options
        .home
        .or_else(dirs::home_dir)
        .context("cannot locate home. Pass --home DIR")?;
    if !selected.is_empty() && !on_path() {
        eprintln!("warning: agents need talanton on PATH. Add its directory before starting them.");
    }
    let path_for = |a: Agent| a.path(&home, use_env);
    ensure!(home.is_absolute(), "use an absolute home directory");
    check_claude_selection(&home, &selected, &path_for)?;
    let mut steps = Vec::new();
    for &agent in Agent::value_variants()
        .iter()
        .filter(|a| selected.contains(a))
    {
        let path = path_for(agent);
        ensure!(
            path.is_absolute(),
            "use an absolute configuration directory for {}",
            agent.name()
        );
        let step = if agent == Agent::Grok {
            grok_plan(&path, &home, use_env, &selected, &path_for)
        } else {
            plan(agent, &path).map(|change| step(agent, &path, change))
        }
        .with_context(|| format!("cannot configure {}", path.display()))?;
        let record = step
            .1
            .as_ref()
            .map(|change| receipt::record(&home, use_env, agent, change))
            .transpose()?;
        steps.push((step, record));
    }
    for ((message, change), record) in steps {
        if !message.is_empty() {
            println!("{message}");
        }
        if let Some(change) = change {
            change.execute(options.dry_run)?;
            if !options.dry_run
                && let Some(record) = record
            {
                record.apply().with_context(|| {
                    format!("cannot save setup record {}", record.path.display())
                })?;
            }
        }
    }
    Ok(0)
}

type Step = (String, Option<Change>);

fn step(agent: Agent, path: &Path, change: Option<Change>) -> Step {
    let message = if change.is_some() {
        String::new()
    } else {
        format!("{}: already configured at {}", agent.name(), path.display())
    };
    (message, change)
}

impl Change {
    fn execute(&self, dry_run: bool) -> Result<()> {
        if dry_run {
            let action = if self.original.is_some() {
                "update"
            } else {
                "create"
            };
            println!("would {action} {}", self.path.display());
        } else {
            self.apply()
                .with_context(|| format!("cannot write {}", self.path.display()))?;
            println!("configured {}", self.path.display());
        }
        Ok(())
    }
}

fn check_claude_selection(
    home: &Path,
    selected: &[Agent],
    path_for: &impl Fn(Agent) -> PathBuf,
) -> Result<()> {
    if selected.contains(&Agent::Claude)
        && !selected.contains(&Agent::Grok)
        && path_for(Agent::Claude) == Agent::Claude.path(home, false)
    {
        let grok = path_for(Agent::Grok);
        ensure!(
            !existing_gate(Agent::Grok, &grok)?
                && !existing_gate(Agent::Grok, &grok.with_file_name("pickcheck.json"))?,
            "Grok would also load the Claude hooks. Review both with --harness claude,grok --dry-run"
        );
    }
    Ok(())
}

fn on_path() -> bool {
    let name = format!("talanton{}", env::consts::EXE_SUFFIX);
    env::var_os("PATH")
        .is_some_and(|paths| env::split_paths(&paths).any(|dir| dir.join(&name).is_file()))
}

fn grok_plan(
    path: &Path,
    home: &Path,
    use_env: bool,
    selected: &[Agent],
    path_for: &impl Fn(Agent) -> PathBuf,
) -> Result<Step> {
    // Grok reads the standard Claude directory. Flat Cursor hooks are off by default.
    let claude = Agent::Claude.path(home, false);
    let from_claude = (selected.contains(&Agent::Claude) && path_for(Agent::Claude) == claude)
        || existing_gate(Agent::Claude, &claude)
            .with_context(|| format!("cannot check {}", claude.display()))?;
    let legacy = path.with_file_name("pickcheck.json");
    let from_legacy = existing_gate(Agent::Grok, &legacy)
        .with_context(|| format!("cannot check {}", legacy.display()))?;
    ensure!(
        !from_legacy || !from_claude,
        "both Claude and legacy Grok hooks would run. Move {} outside the Grok hooks directory after reviewing it, then run setup again",
        legacy.display()
    );
    if !from_claude && !from_legacy {
        return plan(Agent::Grok, path).map(|change| step(Agent::Grok, path, change));
    }
    if !existing_gate(Agent::Grok, path)? {
        return Ok(("grok: reusing compatible hooks".into(), None));
    }
    let original = read(path)?;
    ensure!(
        json_config(original.as_deref())? == json_config(merge(Agent::Grok, None)?.as_deref())?
            && receipt::owns_grok(home, use_env, path, original.as_deref().unwrap_or_default())?,
        "custom Grok hooks would run twice. Review {}",
        path.display()
    );
    ensure!(
        !fs::metadata(path)?.permissions().readonly(),
        "configuration is read-only"
    );
    Ok((
        "grok: use compatible hooks in place of the generated Grok hooks".into(),
        Some(Change {
            path: path.to_owned(),
            original,
            content: "{\"hooks\":{}}\n".to_owned(),
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_input_is_explicit() {
        assert!(parse_selection("  ").unwrap().is_empty());
        assert!(parse_selection("none").unwrap().is_empty());
        assert!(parse_selection("all").unwrap() == Agent::value_variants());
        assert!(parse_selection(" Claude, codex ").unwrap() == [Agent::Claude, Agent::Codex]);
        assert!(parse_selection("claude,unknown").is_err());
    }

    #[test]
    fn setup_updates_only_unmodified_generated_plugins() {
        let old = "previous version";
        let plugin_text = format!("{}\n{old}", plugin_header(old));
        let updated = plugin(Agent::Pi, Some(&plugin_text)).unwrap().unwrap();
        assert!(plugin(Agent::Pi, Some(&updated)).unwrap().is_none());
        assert!(plugin(Agent::Pi, Some(&format!("{plugin_text}\ncustom"))).is_err());
    }

    #[test]
    fn a_concurrent_edit_stops_the_write() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        fs::write(&file, "{}").unwrap();
        let change = plan(Agent::Claude, &file).unwrap().unwrap();
        fs::write(&file, r#"{"new":true}"#).unwrap();
        assert!(change.apply().is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), r#"{"new":true}"#);
    }
}
