#![forbid(unsafe_code)]
//! `heph-verify`: static contract checks and Critic, the `.hephspec`
//! executor over `heph_sim::World`/`heph_spatial`, replay determinism
//! verification and signed evidence bundles.
pub mod check;
pub mod evidence;
pub mod expr;
pub mod project;
pub mod replay;
pub mod runner;

pub use check::{CheckReport, check_project};
pub use evidence::{
    Attachment, BundleInput, EvidenceContext, EvidenceError, SigningKey, VERIFIER_VERSION,
    Verified, VerifyingKey, build_evidence, check_bundle, determinism_bundle, key_id,
    sign_evidence, signing_key_from_seed, spec_bundle, verify_evidence,
};
pub use expr::{Env, EvalError, Val, evaluate};
pub use project::{ActionKind, ActionMap, LoadedProject};
pub use replay::{
    Baseline, FieldDiff, ReplayVerdict, compare_baseline, compare_runs, diff_worlds, load_world,
    locate_divergence, replay_frames, verify_recording,
};
pub use runner::{
    AssertReport, AssertStatus, Checkpoint, HostTick, KERNEL_EVENTS, NamedEvent, NullHost,
    RunOptions, ScriptHost, SpecReport, StepReport, StepStatus, TickDigest, run_spec,
    run_spec_file, sim_inputs,
};

/// Run a spec twice with fresh hosts and compare full per-tick digests.
pub fn determinism_check<H: runner::ScriptHost>(
    p: &LoadedProject,
    spec: &heph_schema::HephSpec,
    opts: &RunOptions,
    mut make_host: impl FnMut() -> H,
) -> (SpecReport, SpecReport, ReplayVerdict) {
    let a = run_spec(p, spec, &mut make_host(), opts);
    let b = run_spec(p, spec, &mut make_host(), opts);
    let v = compare_runs(&a, &b);
    (a, b, v)
}
