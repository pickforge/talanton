// OpenCode 2 server plugin. The host supplies both hook registries.
export default {
  id: "talanton",
  async setup(ctx) {
    await ctx.tool.hook("execute.after", safely(async (event) => {
      const tool = editTools.get(event.tool);
      if (!tool || event.status !== "completed") return;
      const { sessionID, input, result } = event;
      const { location } = await ctx.session.get({ sessionID });
      const reason = await gate(location.directory, sessionID, tool, input);
      if (!reason) return;
      event.result = { ...result, content: appendFeedback(result, reason) };
    }));

    await ctx.session.hook("experimental.idle", safely(async ({ sessionID, background }) => {
      // Only shells and subagents guarantee another idle notification.
      if (background.some((work) =>
        work.sessionID === sessionID && (work.kind === "shell" || work.kind === "subagent")
      )) return;
      const { location } = await ctx.session.get({ sessionID });
      const reason = await gate(location.directory, sessionID);
      if (reason) await ctx.session.synthetic({ sessionID, text: reason });
    }));
  },
};

// A session can disappear while a hook is running. Keep the tool result intact.
function safely(handler) {
  return async (event) => {
    try {
      await handler(event);
    } catch {
      console.warn("Talanton could not finish the OpenCode hook.");
    }
  };
}

function appendFeedback({ content, output }, reason) {
  if (content?.length) {
    return typeof content === "string"
      ? content + "\n\n" + reason
      : [...content, { type: "text", text: reason }];
  }
  // OpenCode displays output only when content is empty.
  const text = typeof output === "string" ? output : JSON.stringify(output);
  return text ? text + "\n\n" + reason : reason;
}
