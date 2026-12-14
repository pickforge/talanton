export default function talanton(pi) {
  function check(ctx, tool, input) {
    return gate(ctx.cwd, ctx.sessionManager.getSessionId(), tool, input, (message) => {
      if (ctx.hasUI) ctx.ui.notify(message, "warning");
      else console.warn(message);
    });
  }

  pi.on("tool_result", async (event, ctx) => {
    const tool = editTools.get(event.toolName);
    if (!tool || event.isError) return;
    const reason = await check(ctx, tool, event.input);
    if (reason) return { content: [...event.content, { type: "text", text: reason }] };
  });
  pi.on("agent_end", async (event, ctx) => {
    const last = event.messages?.findLast((message) => message.role === "assistant");
    if (ctx.signal?.aborted || ["aborted", "error"].includes(last?.stopReason)) return;
    const reason = await check(ctx);
    if (reason && !ctx.signal?.aborted) pi.sendUserMessage(reason, { deliverAs: "followUp" });
  });
}
