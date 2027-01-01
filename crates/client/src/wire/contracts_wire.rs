//! `ContractsWire` - decode target for the `contracts` payload, one
//! wire struct per `io.smearor.*` contract.

use crate::wire::PresentationContractWire;
use crate::wire::RotationContractWire;
use crate::wire::StyleContractWire;
use crate::wire::SurfaceContractWire;
use serde::Deserialize;

/// Decode target for the `contracts` payload - one wire struct per
/// `io.smearor.*` contract, folded into `ProcessInfo`'s `*_report`
/// mirrors by `From<ProcessWire>`.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ContractsWire {
    /// `rotation` (`Rotation1` live report).
    pub rotation: RotationContractWire,
    /// `style` (`Style1` live report).
    pub style: StyleContractWire,
    /// `surface` (`Surface1` live report).
    pub surface: SurfaceContractWire,
    /// `presentation` (`Presentation1` live report).
    pub presentation: PresentationContractWire,
}
