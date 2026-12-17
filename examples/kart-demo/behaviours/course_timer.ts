// 说明性示例：赛道计时门（配合 docs/architecture/06 的 ctx API 设计阅读）
// 起点门：玩家（触发器 mask 只含 player）穿过时开始计时；终点门：停表并广播成绩。
import { defineBehaviour } from "@heph/api";

export default defineBehaviour({
  name: "course_timer",
  label: "赛道计时门",
  params: {
    gate: { type: "enum", values: ["start", "finish"], default: "start" },
  },
  events: ["race.started", "race.finished"],
  state: {
    started: false,
    finished: false,
    startElapsedS: 0,
    elapsedS: 0,
  },
  setup(ctx) {
    ctx.state.started = false;
    ctx.state.finished = false;
    ctx.state.startElapsedS = 0;
    ctx.state.elapsedS = 0;
    // 观测值：供 .hephspec 的 expr 断言与 HUD 读取；不进入状态哈希（权威事实是事件与 ctx.state）
    ctx.debug.watch("race.state", "idle");
    ctx.debug.watch("race.elapsedS", 0);
  },
  handlers: {
    trigger(ctx, ev) {
      if (ctx.params.gate === "start") {
        if (ctx.state.started) return; // 多次穿门只认第一次
        ctx.state.started = true;
        ctx.state.startElapsedS = ctx.time.elapsed;
        ctx.debug.watch("race.state", "running");
        ctx.events.emit("race.started", { entity: ctx.entity.id, tick: ctx.time.tick });
        return;
      }
      // finish
      if (!ctx.state.started || ctx.state.finished) return; // 未开始或已结束：忽略
      ctx.state.finished = true;
      ctx.state.elapsedS = ctx.time.elapsed - ctx.state.startElapsedS;
      ctx.debug.watch("race.state", "finished");
      ctx.debug.watch("race.elapsedS", ctx.state.elapsedS);
      ctx.events.emit("race.finished", { entity: ctx.entity.id, elapsedS: ctx.state.elapsedS });
    },
  },
});
