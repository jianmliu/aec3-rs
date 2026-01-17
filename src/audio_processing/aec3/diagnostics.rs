//! AEC3 diagnostic data for downstream processing.
//!
//! This module exposes internal AEC3 signals that are useful for:
//! - DOA (Direction of Arrival) estimation with echo masking
//! - Beamformer covariance update gating
//! - Residual echo suppression in post-processing

use super::aec3_common::FFT_LENGTH_BY_2_PLUS_1;

/// Diagnostic data from AEC3 internal processing.
///
/// Contains power spectrum estimates useful for downstream DOA and beamforming.
/// These signals help identify echo-contaminated frequency bins.
///
/// # Usage
///
/// ```ignore
/// use aec3_rs::voip::VoipAec3;
///
/// let mut aec = VoipAec3::builder(48000, 1, 1).build().unwrap();
///
/// // After processing a frame
/// aec.process_capture_frame(&capture, false, &mut output)?;
///
/// // Get diagnostic data
/// let diag = aec.get_diagnostics();
///
/// // Use for DOA masking: skip bins where echo_power is high
/// for bin in 0..diag.echo_power.len() {
///     let echo_ratio = diag.echo_power[bin] / (diag.nearend_power[bin] + 1e-10);
///     if echo_ratio < 0.3 {
///         // Safe to use this bin for DOA estimation
///     }
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Aec3Diagnostics {
    /// Echo power spectrum estimate [FFT_LENGTH_BY_2_PLUS_1].
    ///
    /// When linear estimate is usable: from `s2_linear` (linear echo power).
    /// Otherwise: from `r2` (residual echo estimate).
    pub echo_power: [f32; FFT_LENGTH_BY_2_PLUS_1],

    /// Near-end signal power spectrum estimate [FFT_LENGTH_BY_2_PLUS_1].
    ///
    /// When linear estimate is usable: from `e2` (error signal power after linear AEC).
    /// Otherwise: from `y2` (capture signal power).
    pub nearend_power: [f32; FFT_LENGTH_BY_2_PLUS_1],

    /// Residual echo power estimate [FFT_LENGTH_BY_2_PLUS_1].
    ///
    /// Always from `r2`, the non-linear residual echo estimator output.
    pub residual_echo: [f32; FFT_LENGTH_BY_2_PLUS_1],

    /// Whether the linear AEC estimate is usable.
    ///
    /// When true, the adaptive filter has converged and `echo_power`/`nearend_power`
    /// come from the linear filter outputs, which are more accurate.
    pub linear_estimate_usable: bool,
}

impl Default for Aec3Diagnostics {
    fn default() -> Self {
        Self {
            echo_power: [0.0; FFT_LENGTH_BY_2_PLUS_1],
            nearend_power: [0.0; FFT_LENGTH_BY_2_PLUS_1],
            residual_echo: [0.0; FFT_LENGTH_BY_2_PLUS_1],
            linear_estimate_usable: false,
        }
    }
}
