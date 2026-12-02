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

/// Square wave to multiply with a single frequency wave
/// Generates pulses of a fixed size, with the time between
/// pulses being variable.
pub struct SquareWave {
    // Pulse length in seconds
    pulse_len: FixedPoint,
    // Time period in seconds
    time_pd: FixedPoint,
    on_percent: FixedPoint,
    phase: FixedPoint,
    beep_phase: FixedPoint,
    last_beep_started: FixedPoint,
}
// Keep track of current time through period, if time
// beeps started every time_pd/(1/on_pct) seconds
// Just keep track of when last beep started and put
// wait for less time the higher on_percent is.
// It'll naturally turn into one continuous pulse
// above a certain amount.
// - Could add at some point trapezoid profile.

impl SquareWave {
    pub fn new(time_pd: FixedPoint, pulse_len: FixedPoint) -> Self {
        Self {
            pulse_len,
            time_pd,
            on_percent: FixedPoint::from(0),
            phase: FixedPoint::from(0),
            beep_phase: FixedPoint::from(0),
            last_beep_started: FixedPoint::from(0),
        }
    }
    pub fn set_on_percent(&mut self, on_percent: FixedPoint) {
        if on_percent > FixedPoint::from(1) {
            self.on_percent = FixedPoint::from(1);
        } else if on_percent < FixedPoint::from(0) {
            self.on_percent = FixedPoint::from(0);
        } else {
            self.on_percent = on_percent;
        }
    }
    pub fn tick(&mut self) {
        self.phase = (self.phase + (FixedPoint::from(1) / (I2S_SAMPLE_RATE as i32))) % self.time_pd;
        // let is_beeping = self.last_beep_started
        let last = if self.last_beep_started>self.phase {
            self.last_beep_started-self.time_pd
        }
        else{
            self.last_beep_started
        };
        let beep_time = self.phase-last;
        // if beep_time-self.pulse_len
    }
}
