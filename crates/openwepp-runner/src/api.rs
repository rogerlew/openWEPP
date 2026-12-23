use std::path::PathBuf;

use crate::policy::SidecarPolicy;

/// A previously committed supplied-native checkpoint and its caller-provided
/// digest. Authentication and state restoration remain owned by the
/// hillslope CLI; the worker only preserves this typed argument pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuppliedNativeResume {
    pub checkpoint_path: PathBuf,
    pub checkpoint_sha256: String,
}

/// Existing supplied-native restart controls that a supervised worker may
/// forward to the hillslope CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SuppliedNativeRestart {
    pub stop_after_commit: bool,
    pub resume: Option<SuppliedNativeResume>,
}

#[derive(Debug, Clone)]
pub struct RunnerLaunchRequest {
    pub hillslope_binary: PathBuf,
    pub run_dir: PathBuf,
    pub run_file: PathBuf,
    pub output_dir: PathBuf,
    pub sidecar_policy: SidecarPolicy,
    pub legacy_sidecar_discovery: bool,
    pub manifest_path: Option<PathBuf>,
    pub supplied_native_restart: SuppliedNativeRestart,
}

#[derive(Debug, Clone)]
pub struct HillslopeRunRequest {
    pub run_dir: PathBuf,
    pub run_file: PathBuf,
    pub output_dir: PathBuf,
    pub sidecar_policy: SidecarPolicy,
    pub legacy_sidecar_discovery: bool,
    pub manifest_path: Option<PathBuf>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum HillslopeRuntimeSelection {
    #[default]
    DefaultCandidate,
    DirectProductionExecutor,
}

impl HillslopeRuntimeSelection {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DefaultCandidate => "default-candidate",
            Self::DirectProductionExecutor => "direct-production-executor",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum HillslopeDefaultRuntimeActivation {
    #[default]
    DirectProductionCandidate,
}

impl HillslopeDefaultRuntimeActivation {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DirectProductionCandidate => "direct-production-candidate",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HillslopeRuntimeSelectionPolicy {
    requested: HillslopeRuntimeSelection,
    default_activation: HillslopeDefaultRuntimeActivation,
}

impl HillslopeRuntimeSelectionPolicy {
    #[must_use]
    pub const fn new(
        requested: HillslopeRuntimeSelection,
        default_activation: HillslopeDefaultRuntimeActivation,
    ) -> Self {
        Self {
            requested,
            default_activation,
        }
    }

    #[must_use]
    pub const fn requested(self) -> HillslopeRuntimeSelection {
        self.requested
    }

    #[must_use]
    pub const fn default_activation(self) -> HillslopeDefaultRuntimeActivation {
        self.default_activation
    }

    #[must_use]
    pub const fn resolve(self) -> HillslopeRuntimeSelectionResolution {
        match self.requested {
            HillslopeRuntimeSelection::DefaultCandidate => HillslopeRuntimeSelectionResolution {
                requested: self.requested,
                selected: HillslopeRuntimeSelection::DirectProductionExecutor,
                default_activation: self.default_activation,
                selection_reason: "default-candidate-direct-production-single-authority",
                fallback_reason: None,
            },
            HillslopeRuntimeSelection::DirectProductionExecutor => {
                HillslopeRuntimeSelectionResolution {
                    requested: self.requested,
                    selected: HillslopeRuntimeSelection::DirectProductionExecutor,
                    default_activation: self.default_activation,
                    selection_reason: "explicit-direct-production",
                    fallback_reason: None,
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HillslopeRuntimeSelectionResolution {
    requested: HillslopeRuntimeSelection,
    selected: HillslopeRuntimeSelection,
    default_activation: HillslopeDefaultRuntimeActivation,
    selection_reason: &'static str,
    fallback_reason: Option<&'static str>,
}

impl HillslopeRuntimeSelectionResolution {
    #[must_use]
    pub const fn requested(self) -> HillslopeRuntimeSelection {
        self.requested
    }

    #[must_use]
    pub const fn selected(self) -> HillslopeRuntimeSelection {
        self.selected
    }

    #[must_use]
    pub const fn default_activation(self) -> HillslopeDefaultRuntimeActivation {
        self.default_activation
    }

    #[must_use]
    pub const fn selection_reason(self) -> &'static str {
        self.selection_reason
    }

    #[must_use]
    pub const fn fallback_reason(self) -> Option<&'static str> {
        self.fallback_reason
    }
}

#[derive(Debug, Clone)]
pub struct HillslopeRunReport {
    /// Empty only for the explicit native result route, which cannot
    /// manufacture a legacy PASS file.
    pub output_pass: PathBuf,
    /// Empty only for the explicit native result route, which cannot
    /// manufacture a legacy LOSS file.
    pub output_loss: PathBuf,
    /// The May prefix is reported here with no completed native day.
    pub optional_outputs: Vec<PathBuf>,
    pub manifest_path: PathBuf,
    pub sidecar_warnings: Vec<String>,
    /// Separate receipt-derived native result. Legacy reports leave this
    /// absent and continue to use their existing output fields.
    pub native_daily_result: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct ReleaseLintReport {
    pub checked_binaries: Vec<PathBuf>,
}
