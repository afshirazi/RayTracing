use crate::light::{LightSampler, Lights};

use super::{LightSampleContext, SampledLight};

pub struct UniformLightSampler<'a> {
    lights: &'a [Lights],
}

impl<'a> UniformLightSampler<'a> {
    pub fn new(lights: &'a [Lights]) -> Self {
        Self { lights }
    }
}

impl<'a> LightSampler<'a> for UniformLightSampler<'a> {
    fn sample(&'a self, _: &LightSampleContext, u: f32) -> Option<SampledLight<'a>> {
        if self.lights.is_empty() {
            None
        } else {
            let light_idx = ((u * self.lights.len() as f32) as usize).min(self.lights.len() - 1);
            Some(SampledLight::new(
                &self.lights[light_idx],
                1.0 / self.lights.len() as f32,
            ))
        }
    }
}
