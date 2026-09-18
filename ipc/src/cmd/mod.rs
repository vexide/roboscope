//! Commands sent from user code to devices.
//!
//! These events are intended to be consumed by physics simulators or device controllers.

use derive_more::{Deref, From, TryInto};
use iceoryx2::prelude::ZeroCopySend;

use crate::SMART_DEVICES_COUNT;

pub mod motor;

use motor::MotorCommand;

/// A packet which reports the most recent commands from a robot controller to its peripherals.
#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend, Default, Deref)]
#[repr(C)]
pub struct RobotOutputs(pub [DeviceCommand; SMART_DEVICES_COUNT]);

/// A type-erased device command.
#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend, Default, From, TryInto)]
#[repr(C)]
pub enum DeviceCommand {
    #[default]
    Empty,
    Motor(MotorCommand),
}
