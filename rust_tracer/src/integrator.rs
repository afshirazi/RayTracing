use crate::light::{LightSampler, LightSamplers, Lights, PointLight};
use crate::math::Vec3;
use crate::objects::Object;
use crate::sampler::Sampler;
use crate::spectrum::sampled_spectrum::{SampledSpectrum, SampledWavelengths};

pub mod simple_path_integrator;

pub trait Integrator {
    fn shadow_rays<'a>(
        point: &Vec3,
        main_obj: &Object,
        objects: &[Object],
        lights: &'a [PointLight],
    ) -> Vec<&'a PointLight>;

    /// mirrors Li() from PBRT
    fn incident_radiance(
        ray: &Vec3,
        origin: &Vec3,
        sampled_wavelengths: &SampledWavelengths,
        sampler: &impl Sampler,
        objects: &[Object],
        lights: &LightSamplers,
        src_obj: Option<&Object>,
        depth: u8,
    ) -> SampledSpectrum;
}
