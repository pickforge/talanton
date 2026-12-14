//! Keep proof of what setup added, never a copy of the user's settings.
use super::*;
use crate::{native::hash, uninstall::Plan};
use serde::Serialize;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    // Only a file created by setup can be removed as a whole.
    created: Option<String>,
    events: Vec<String>,
}

fn location(home: &Path, use_env: bool, agent: Agent, path: &Path) -> Result<PathBuf> {
    let state = if use_env {
        crate::hooks::state_dir()?
    } else {
        crate::hooks::state_under(home)
    };
    ensure!(
        state.is_absolute(),
        "use an absolute state directory for setup"
    );
    let key = hash(path.as_os_str().as_encoded_bytes());
    Ok(state
        .join("setup")
        .join(format!("{}-{key}.json", agent.name())))
}

impl Record {
    fn owns(&self, text: &str) -> bool {
        self.created
            .as_ref()
            .is_some_and(|digest| *digest == hash(text.as_bytes()))
    }
}

pub(super) fn owns_grok(home: &Path, use_env: bool, path: &Path, text: &str) -> Result<bool> {
    let file = location(home, use_env, Agent::Grok, path)?;
    let Some(saved) = read(&file)? else {
        return Ok(false);
    };
    Ok(serde_json::from_str::<Record>(&saved)?.owns(text))
}

fn is_plugin(agent: Agent) -> bool {
    matches!(agent, Agent::Pi | Agent::Omp | Agent::Opencode)
}

pub(super) fn record(home: &Path, use_env: bool, agent: Agent, change: &Change) -> Result<Change> {
    let path = location(home, use_env, agent, &change.path)?;
    let original = read(&path)?;
    let old: Record = original
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?
        .unwrap_or_default();
    let created = change.original.as_deref().is_none_or(|text| old.owns(text));
    let mut saved = Record {
        created: created.then(|| hash(change.content.as_bytes())),
        events: vec![],
    };
    if !is_plugin(agent) {
        let before = json_config(change.original.as_deref())?;
        let after = json_config(Some(&change.content))?;
        for (name, matcher) in events(agent) {
            let event = event_name(agent, name, &after["hooks"]);
            let generated = entry(agent, event, matcher);
            let contains = |value: &Value| {
                value["hooks"][event]
                    .as_array()
                    .is_some_and(|a| a.contains(&generated))
            };
            if contains(&after) && (!contains(&before) || old.events.iter().any(|e| e == event)) {
                saved.events.push(event.to_owned());
            }
        }
    }
    Ok(Change {
        path,
        original,
        content: serde_json::to_string(&saved)?,
    })
}

pub(crate) fn removals(home: &Path, use_env: bool, plan: &mut Plan) -> Result<()> {
    for &agent in Agent::value_variants() {
        let path = agent.path(home, use_env);
        ensure!(
            path.is_absolute(),
            "use an absolute configuration directory for {}",
            agent.name()
        );
        let file = location(home, use_env, agent, &path)?;
        let Some(saved) = read(&file).with_context(|| format!("cannot read {}", file.display()))?
        else {
            continue;
        };
        let record: Record = serde_json::from_str(&saved)
            .with_context(|| format!("invalid setup record {}", file.display()))?;
        match read(&path) {
            Ok(None) => {}
            Ok(Some(text)) if record.owns(&text) => plan.remove(&path, text.as_bytes()),
            Ok(Some(text)) if !is_plugin(agent) => match strip(agent, &text, &record) {
                Ok(Some(content)) => plan.edit(Change {
                    path,
                    original: Some(text),
                    content,
                }),
                _ => plan.keep(&path),
            },
            _ => plan.keep(&path),
        }
        plan.remove(&file, saved.as_bytes());
    }
    Ok(())
}

// Remove one exact, unique entry per recorded event. Borrow the original
// spans so other hooks keep their whitespace, ordering and numeric precision.
fn strip(agent: Agent, text: &str, record: &Record) -> Result<Option<String>> {
    #[derive(Deserialize)]
    struct Settings<'a> {
        #[serde(borrow)]
        hooks: std::collections::HashMap<String, &'a RawValue>,
    }
    let settings: Settings = serde_json::from_str(text)?;
    let mut spans = Vec::new();
    for (name, matcher) in events(agent) {
        let Some(event) = record.events.iter().find(|e| {
            e.as_str() == name
                || (agent == Agent::Grok
                    && matches!(
                        (name, e.as_str()),
                        ("post_tool_use", "PostToolUse") | ("stop", "Stop")
                    ))
        }) else {
            continue;
        };
        let Some(raw) = settings.hooks.get(event) else {
            continue;
        };
        let items: Vec<&RawValue> = serde_json::from_str(raw.get())?;
        let generated = entry(agent, event, matcher);
        let mut matches = items.iter().enumerate().filter(|(_, item)| {
            serde_json::from_str::<Value>(item.get()).is_ok_and(|v| v == generated)
        });
        let Some((i, _)) = matches.next() else {
            continue;
        };
        if matches.next().is_some() {
            continue;
        }
        let start = |i: usize| items[i].get().as_ptr() as usize - text.as_ptr() as usize;
        let end = |i: usize| start(i) + items[i].get().len();
        spans.push(if i > 0 {
            end(i - 1)..end(i)
        } else if items.len() > 1 {
            start(0)..start(1)
        } else {
            start(0)..end(0)
        });
    }
    if spans.is_empty() {
        return Ok(None);
    }
    spans.sort_by_key(|span| span.start);
    let mut result = text.to_owned();
    for span in spans.into_iter().rev() {
        result.replace_range(span, "");
    }
    json_config(Some(&result))?;
    Ok(Some(result))
}
