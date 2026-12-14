// Installed by talanton setup. The agent supplies the JavaScript runtime.
import { execFile } from "node:child_process";

const editTools = new Map([
  ["edit", "Edit"], ["write", "Write"], ["multiedit", "Edit"],
  ["apply_patch", "apply_patch"], ["patch", "apply_patch"],
]);

function gate(cwd, session, tool, input, warn = console.warn) {
  return new Promise((resolve) => {
    const child = execFile("talanton", ["hook", "codex"], { cwd, timeout: 30000 }, (error, stdout, stderr) => {
      if (error) warn("Talanton hook failed: " + error.message);
      if (!error && stderr && !stdout.trim()) warn(stderr.trim());
      try {
        resolve(!error && stdout.trim() ? JSON.parse(stdout).reason : undefined);
      } catch {
        warn("Invalid Talanton hook output");
        resolve(undefined);
      }
    });
    child.stdin.on("error", () => {}); // execFile reports a missing executable.
    child.stdin.end(JSON.stringify({
      hook_event_name: tool ? "PostToolUse" : "Stop",
      session_id: session, cwd, tool_name: tool, tool_input: input,
    }));
  });
}
