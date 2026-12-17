#![forbid(unsafe_code)]
pub use heph_schema::{QPose, QQuat, XRF_VERSION, XRInputFrame, XrMode};
use serde::{Deserialize, Serialize};
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum XrError {
    #[error("invalid pose or quantization overflow")]
    Pose,
    #[error("expected frame sequence {0}")]
    Sequence(u32),
    #[error("unsupported XR recording version")]
    Version,
}
/// Host-side conversion. Omit the largest component with its sign made positive.
/// On reconstruction choose the equivalent quaternion with w >= 0.
pub fn quantize_pose(position: [f64; 3], rotation: [f64; 4]) -> Result<QPose, XrError> {
    let mut p = [0; 3];
    for (dest, x) in p.iter_mut().zip(position) {
        let n = (x * 65536.).round_ties_even();
        if !(i32::MIN as f64..=i32::MAX as f64).contains(&n) {
            return Err(XrError::Pose);
        }
        *dest = n as i32
    }
    let norm = rotation.iter().map(|x| x * x).sum::<f64>().sqrt();
    if !norm.is_finite() || norm == 0. {
        return Err(XrError::Pose);
    }
    let mut idx = 0;
    for i in 1..4 {
        if rotation[i].abs() > rotation[idx].abs() {
            idx = i
        }
    }
    let mut v = [0; 3];
    let mut j = 0;
    for (i, x) in rotation.iter().enumerate() {
        if i != idx {
            v[j] = (x / norm * rotation[idx].signum() * std::f64::consts::SQRT_2 * 32767.)
                .round_ties_even() as i16;
            j += 1
        }
    }
    Ok(QPose {
        p,
        q: QQuat { idx: idx as u8, v },
    })
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recording {
    pub version: String,
    pub mode: XrMode,
    pub frames: Vec<XRInputFrame>,
}
#[derive(Clone, Debug)]
pub struct SimXrBackend {
    recording: Recording,
    cursor: usize,
}
impl SimXrBackend {
    pub fn new(mode: XrMode) -> Self {
        Self {
            recording: Recording {
                version: XRF_VERSION.into(),
                mode,
                frames: vec![],
            },
            cursor: 0,
        }
    }
    pub fn from_recording(r: Recording) -> Result<Self, XrError> {
        if r.version != XRF_VERSION {
            return Err(XrError::Version);
        }
        let mut backend = Self::new(r.mode);
        for f in r.frames {
            backend.record(f)?
        }
        Ok(backend)
    }
    pub fn record(&mut self, frame: XRInputFrame) -> Result<(), XrError> {
        let seq = self.recording.frames.len() as u32;
        if frame.seq != seq {
            return Err(XrError::Sequence(seq));
        }
        self.recording.frames.push(frame);
        Ok(())
    }
    pub fn recording(&self) -> &Recording {
        &self.recording
    }
    pub fn rewind(&mut self) {
        self.cursor = 0
    }
    pub fn sample(&self, tick: usize) -> Option<&XRInputFrame> {
        self.recording.frames.get(tick)
    }
}
impl Iterator for SimXrBackend {
    type Item = XRInputFrame;
    fn next(&mut self) -> Option<Self::Item> {
        let frame = self.sample(self.cursor)?.clone();
        self.cursor += 1;
        Some(frame)
    }
}
#[test]
fn modes_and_quantization() {
    for mode in [XrMode::Vr, XrMode::Ar, XrMode::Mr] {
        let mut b = SimXrBackend::new(mode);
        let pose = quantize_pose([0.5, 0., 0.], [0., 0., 0., -1.]).unwrap();
        assert_eq!(pose.p[0], 32768);
        assert_eq!(pose.q, QQuat::default());
        let f = XRInputFrame {
            head: Some(pose),
            ..Default::default()
        };
        b.record(f.clone()).unwrap();
        assert!(b.record(f.clone()).is_err());
        assert_eq!(b.next(), Some(f.clone()));
        assert_eq!(b.next(), None);
        b.rewind();
        assert_eq!(b.next(), Some(f));
    }
    assert!(quantize_pose([32768.; 3], [1.; 4]).is_err());
}
