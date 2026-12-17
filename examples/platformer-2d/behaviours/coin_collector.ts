// 硬币收集器 / 门计数（同一脚本复用两种 role）
// - role: "coin" 挂在 Coin_1..3：被带 player 标签的实体触发 → 发出 coin.collected，然后 despawn。
// - role: "door" 挂在 Door：监听 coin.collected 并累计；达到 requiredCoins 后发出 door.opened，
//   并在 ctx.debug.watch 上维护 coins.collected / door.open 供 .hephspec 断言。
import { defineBehaviour } from "@heph/api";

export default defineBehaviour({
  name: "coin_collector",
  label: "硬币收集器 / 门计数",
  params: {
    role: { type: "enum", values: ["coin", "door"], default: "coin" },
    coinId: { type: "string", default: "coin_1" },
    requiredCoins: { type: "integer", default: 3 },
  },
  events: ["coin.collected", "door.opened"],
  state: {
    collected: false,
    count: 0,
    open: false,
  },
  setup(ctx) {
    ctx.state.collected = false;
    ctx.state.count = 0;
    ctx.state.open = false;

    if (ctx.params.role === "door") {
      ctx.debug.watch("coins.collected", 0);
      ctx.debug.watch("door.open", false);
      ctx.events.on("coin.collected", () => {
        ctx.state.count += 1;
        ctx.debug.watch("coins.collected", ctx.state.count);
        if (!ctx.state.open && ctx.state.count >= ctx.params.requiredCoins) {
          ctx.state.open = true;
          ctx.debug.watch("door.open", true);
          ctx.events.emit("door.opened", {
            count: ctx.state.count,
            requiredCoins: ctx.params.requiredCoins,
            tick: ctx.time.tick,
          });
        }
      });
    }
  },
  handlers: {
    trigger(ctx, ev) {
      if (ctx.params.role !== "coin" || ctx.state.collected) return;
      // 只响应玩家；触发器 mask 已在场景中限定为 player，这里做双重保险。
      if (ev.other && Array.isArray(ev.other.tags) && !ev.other.tags.includes("player")) return;

      ctx.state.collected = true;
      ctx.events.emit("coin.collected", {
        coinId: ctx.params.coinId,
        entity: ctx.entity.id,
        tick: ctx.time.tick,
      });
      ctx.entity.despawn();
    },
  },
});
