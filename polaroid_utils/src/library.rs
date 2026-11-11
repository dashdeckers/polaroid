//! This crate as a kernel library: the name polaroid finds it by, and the kernels it exports.

use polaroid_plugin::{KernelDescription, Library};

use crate::{AggLists, AggSlices, ApplyButterworth, ApplyFft, ApplyInterp, CumAggRuns, ZipBinary};

/// The kernel library `utils`, which describes its seven kernels.
pub struct Utils;

impl Library for Utils {
    const NAME: &'static str = "utils";

    fn kernels() -> Vec<KernelDescription> {
        vec![
            KernelDescription::of::<AggLists>(),
            KernelDescription::of::<AggSlices>(),
            KernelDescription::of::<ApplyButterworth>(),
            KernelDescription::of::<ApplyFft>(),
            KernelDescription::of::<ApplyInterp>(),
            KernelDescription::of::<CumAggRuns>(),
            KernelDescription::of::<ZipBinary>(),
        ]
    }
}
