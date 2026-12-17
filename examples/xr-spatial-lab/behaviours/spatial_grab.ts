// 空间抓取状态机：hover → grab → hold → release(throw)，并在释放时检查是否落入墙面锚点吸附半径。
// 由 xrInteractable 的 grab/select 动作触发；桌面模拟与真机控制器走同一条 InputFrame.xr 通道。
import { defineBehaviour } from "@heph/api";

function distance(a: number[], b: number[]): number {
  return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
}

export default defineBehaviour({
  name: "spatial_grab",
  label: "空间抓取（hover → grab → hold → release/throw）",
  params: {
    targetAnchor: { type: "string", default: "WallAnchor" },
    snapRadius: { type: "number", default: 0.35 },
    throwScale: { type: "number", default: 2.5 },
  },
  events: ["xr.grab.start", "xr.grab.end", "anchor.placed"],
  state: {
    phase: "hover",
    hand: null,
    grabTick: 0,
  },
  setup(ctx) {
    ctx.state.phase = "hover";
    ctx.state.hand = null;
    ctx.state.grabTick = 0;
    ctx.debug.watch("cube.phase", "hover");
    ctx.debug.watch("cube.grabbed", false);
  },
  handlers: {
    grabStart(ctx, ev) {
      if (ctx.state.phase === "hold") return;
      ctx.state.phase = "hold";
      ctx.state.hand = ev.hand ?? "right";
      ctx.state.grabTick = ctx.time.tick;
      ctx.debug.watch("cube.phase", "hold");
      ctx.debug.watch("cube.grabbed", true);
      ctx.events.emit("xr.grab.start", {
        entity: ctx.entity.id,
        hand: ctx.state.hand,
        tick: ctx.time.tick,
      });
    },
    grabEnd(ctx, ev) {
      if (ctx.state.phase !== "hold") return;
      ctx.state.phase = "release";
      ctx.debug.watch("cube.phase", "release");
      ctx.debug.watch("cube.grabbed", false);
      ctx.events.emit("xr.grab.end", {
        entity: ctx.entity.id,
        hand: ctx.state.hand,
        tick: ctx.time.tick,
        throwScale: ctx.params.throwScale,
        throwSpeed: ev.throwSpeed ?? 0,
      });

      // 释放时若位于目标锚点吸附半径内，则吸附并发出 anchor.placed。
      const anchor = ctx.world.findByName(ctx.params.targetAnchor);
      if (anchor && distance(ctx.entity.pos, anchor.pos) <= ctx.params.snapRadius) {
        ctx.entity.set("xrAnchor", { space: "world", persistent: false });
        ctx.events.emit("anchor.placed", {
          entity: ctx.entity.id,
          anchor: anchor.name,
          tick: ctx.time.tick,
        });
      }
    },
  },
});
