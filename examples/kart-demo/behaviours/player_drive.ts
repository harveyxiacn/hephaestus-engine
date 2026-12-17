// 玩家卡丁车输入驱动：把 input/actions.json 的动作接到载具控制。
// 与 scenes/main.scene.json 的 PlayerKart / prefabs/player_kart.prefab.json 的 behaviour 组件配套。
import { defineBehaviour } from "@heph/api";

export default defineBehaviour({
  name: "player_drive",
  label: "玩家卡丁车输入驱动",
  params: {
    steerRate: { type: "number", default: 1.0 },
  },
  state: {
    throttle: 0,
    brake: 0,
    steer: 0,
    drifting: false,
  },
  setup(ctx) {
    ctx.state.throttle = 0;
    ctx.state.brake = 0;
    ctx.state.steer = 0;
    ctx.state.drifting = false;
    ctx.debug.watch("player.speed", 0);
  },
  tick(ctx) {
    const throttle = ctx.input.down("accelerate") ? ctx.input.axis("accelerate") : 0;
    const brake = ctx.input.down("brake") ? ctx.input.axis("brake") : 0;
    const steer = ctx.input.down("steer") ? ctx.input.axis("steer") * ctx.params.steerRate : 0;

    ctx.state.throttle = throttle;
    ctx.state.brake = brake;
    ctx.state.steer = steer;
    ctx.state.drifting = ctx.input.down("drift");

    ctx.entity.pilot({
      throttle: ctx.state.throttle,
      brake: ctx.state.brake,
      steer: ctx.state.steer,
      drift: ctx.state.drifting,
    });

    ctx.debug.watch("player.speed", ctx.entity.vehicle()?.speed ?? 0);
  },
});
