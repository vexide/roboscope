use iceoryx2::prelude::ZeroCopySend;

/// A sensor reading from a distance sensor.
#[derive(Debug, Copy, Clone, PartialEq, ZeroCopySend)]
#[repr(C)]
pub struct DistanceSnapshot {
    /// The distance of the object from the sensor, in millimeters.
    ///
    /// Distance values should be in the range `[20, 2000]`. Additionally, a value of 9999 indicates
    /// that no object was found.
    pub distance: u32,
    /// A value indicating the confidence of the reading in the range `[0, 63]`.
    ///
    /// A confidence of 63 is very high and lower values indicate lower confidence. When confidence
    /// is unavailable (which is the case if [`Self::distance`] > 200), a value of 10 is used.
    pub confidence: u32,
    /// The internal status code of the distance sensor.
    ///
    /// Values of `0x82` and `0x86` indicate normal operation, while a status code of `0x00`
    /// indicates that the sensor is still initializing.
    pub status: u32,
    /// A guess at the object's size, in the range [0, 400].
    ///
    /// A value of -1 indicates that no guess is available. According to the PROS documentation,
    /// an 18" &times; 30" grey card will be result in a value of approximately 75 in typical room
    /// lighting.
    pub object_size: i32,
    /// Approach velocity of the object in m/s, with a low-pass filter applied.
    pub object_velocity: f64,
}

impl Default for DistanceSnapshot {
    fn default() -> Self {
        Self {
            distance: 9999,
            confidence: 0,
            status: 0,
            object_size: -1,
            object_velocity: 0.0,
        }
    }
}
