use crate::{config::I2S_SAMPLE_RATE, core::math::FixedPoint, sensors::core::utils::fpsin};

pub struct AudioWave {
    frequency: u32,
    phase: FixedPoint,
}
impl AudioWave {
    #[must_use]
    pub fn new(freq: u32) -> Self {
        Self {
            frequency: freq,
            phase: FixedPoint::from(0),
        }
    }
    pub fn tick(&mut self) -> FixedPoint {
        let sin_frequency_samples_per_cycle: u32 = I2S_SAMPLE_RATE / self.frequency;
        let add_amt_low = FixedPoint::from(360) / sin_frequency_samples_per_cycle as i32;
        self.phase = (self.phase + add_amt_low) % FixedPoint::from(360);
        self.sample()
    }
    pub fn sample(&self) -> FixedPoint {
        fpsin(self.phase)
    }
}
