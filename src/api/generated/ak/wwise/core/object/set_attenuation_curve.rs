// Generated bindings for ak.wwise.core.object.setAttenuationCurve

#![allow(unused_imports)]
#![allow(dead_code)]

use crate::api::generated::primitives::*;

/// Arguments for `ak.wwise.core.object.setAttenuationCurve`.
///
/// Sets the specified attenuation curve for a given attenuation object.
#[derive(Debug, Clone, serde::Serialize)]
pub struct CoreObjectSetAttenuationCurveArgs {
    /// The ID (GUID), name, or path of attenuation object.
    pub object: ObjectRef,
    /// The ID (GUID) or unique name of the platform to set curves. Set to null-guid for unlinked curve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<PlatformRef>,
    /// The type of attenuation curve.
    #[serde(rename = "curveType")]
    pub curve_type: AttenuationCurveType,
    /// The attenuation curve.
    pub points: Vec<CurvePoint2D>,
    /// Defines if the curve has no points, has its own set of points, uses those of the VolumeDryUsage curve, or uses the global curve defined in the Project Settings.
    #[serde(rename = "use")]
    pub use_: AttenuationCurveUse,
}

impl CoreObjectSetAttenuationCurveArgs {
    /// Creates a new [`CoreObjectSetAttenuationCurveArgs`] with the required fields.
    pub fn new(
        object: ObjectRef,
        curve_type: AttenuationCurveType,
        use_: AttenuationCurveUse,
        points: impl Into<Vec<CurvePoint2D>>,
    ) -> Self {
        Self {
            object,
            curve_type,
            use_,
            points: points.into(),
            platform: None,
        }
    }

    /// The ID (GUID) or unique name of the platform to set curves. Set to null-guid for unlinked curve.
    pub fn platform(mut self, platform: PlatformRef) -> Self {
        self.platform = Some(platform);
        self
    }
}
