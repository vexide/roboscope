use bitflags::bitflags;
use derive_more::From;
use iceoryx2::prelude::ZeroCopySend;

#[repr(C)]
#[derive(Debug, Clone, Copy, Eq, PartialEq, ZeroCopySend, Default)]
pub struct MotorStatus(pub u32);

#[repr(C)]
#[derive(Debug, Clone, Copy, Eq, PartialEq, ZeroCopySend, Default)]
pub struct MotorFaults(pub u32);

bitflags! {
    impl MotorStatus: u32 {
        /// Failed to communicate with the motor
        const BUSY = 1 << 0;

        // The real values for these are unknown, but it seems as though they are flags.
        const ZERO_POSITION = 1 << 1;
        const ZERO_VELOCITY = 1 << 2;

        // The source may set any bits
        const _ = !0;
    }

    impl MotorFaults: u32 {
        /// The motor's temperature is above its limit.
        const OVER_TEMPERATURE = 0x01;

        /// The motor is over current.
        const OVER_CURRENT = 0x04;

        /// The motor's H-bridge has encountered a fault.
        const DRIVER_FAULT = 0x02;

        /// The motor's H-bridge is over current.
        const DRIVER_OVER_CURRENT = 0x08;

        // The source may set any bits
        const _ = !0;
    }

}

pub const MOTOR_TICKS_PER_ROTATION: usize = 4096;

#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend, Default, From)]
#[repr(C)]
pub struct MotorSnapshot {
    /// Measured motor encoder tick reading, where 4096 ticks = 1 rotation.
    ///
    /// Gearset is not taken into consideration in this value.
    pub raw_position: i32,
    /// Measured motor encoder tick readings per second, where 4096 ticks = 1 rotation.
    ///
    /// Gearset is not taken into consideration in this value.
    pub raw_velocity: i32,
    /// Various motor status flags.
    pub flags: MotorStatus,
    /// Various motor fault flags.
    pub faults: MotorFaults,
    /// The temperature of the motor in °C, which should have a resolution of 5°C.
    pub temperature: i32,
    /// The current draw of the motor in milliamperes (mA).
    pub current: i32,
    /// The power draw of the motor in Watts.
    pub power: f64,
    /// The torque output of the motor in Nm.
    pub torque: f64,
    /// The efficiency of the motor from 0 to 100.
    pub efficiency: f64,
    /// The voltage which is currently being applied to the motor in millivolts.
    pub applied_voltage: i32,
}
