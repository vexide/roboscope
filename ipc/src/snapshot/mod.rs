//! IPC packets which hold a snapshot of a device's readings.
//!
//! These values are intended to be produced by a physics simulator or real sensor and consumed
//! by robot code or a visualizer.
//!
//! To publish device readings or consume readings published from another process, see
//! [`SimServices::device_readings`](crate::SimServices::device_readings) and
//! [`SimServices::publish_device_readings`](crate::SimServices::publish_device_readings).

use std::time::{Duration, SystemTime};

use derive_more::{From, TryInto};
use iceoryx2::prelude::ZeroCopySend;
use vex_sdk::V5_DeviceType;

use crate::SMART_DEVICES_COUNT;

pub mod controller;
pub mod distance;
pub mod motor;

/// A packet which reports the most recent readings from all of a V5 brain's smart ports.
#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend, Default)]
#[repr(C)]
pub struct DeviceReadings {
    /// The captured device state.
    pub snapshots: [DeviceSnapshot; SMART_DEVICES_COUNT],
    /// Duration in milliseconds since [`UNIX_EPOCH`] which these readings are from.
    ///
    /// [`UNIX_EPOCH`]: std::time::SystemTime::UNIX_EPOCH
    pub timestamp: u64,
}

impl DeviceReadings {
    /// Get the time at which the readings were taken.
    pub fn system_time(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_millis(self.timestamp)
    }
}

/// A type-erased reading from a sensor or other device.
#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend, Default, From, TryInto)]
#[try_into(owned, ref, ref_mut)]
#[repr(C)]
pub enum DeviceSnapshot {
    #[default]
    Empty,
    Generic(GenericSnapshot),
    Distance(distance::DistanceSnapshot),
    Motor(motor::MotorSnapshot),
}

impl DeviceSnapshot {
    pub fn readings_mut<T>(&mut self) -> Option<&mut T>
    where
        for<'a> &'a mut T: TryFrom<&'a mut DeviceSnapshot>,
    {
        self.try_into().ok()
    }

    pub fn readings<T>(&self) -> Option<&T>
    where
        for<'a> &'a T: TryFrom<&'a DeviceSnapshot>,
    {
        self.try_into().ok()
    }

    pub fn kind(&self) -> V5_DeviceType {
        match self {
            DeviceSnapshot::Empty => V5_DeviceType::kDeviceTypeNoSensor,
            DeviceSnapshot::Generic(_) => V5_DeviceType::kDeviceTypeGenericSensor,
            DeviceSnapshot::Distance(_) => V5_DeviceType::kDeviceTypeDistanceSensor,
            DeviceSnapshot::Motor(_) => V5_DeviceType::kDeviceTypeMotorSensor,
        }
    }
}

/// A reading from a Generic device.
///
/// A Generic device is an actual kind of device similar to distance sensors and motors. If you are
/// looking for a type-erased device snapshot, see [`DeviceSnapshot`].
#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend, Default)]
#[repr(C)]
pub struct GenericSnapshot {
    /// The device's reading.
    pub value: i32,
}
