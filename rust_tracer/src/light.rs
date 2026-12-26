mod area_light;
mod point_light;
mod uniform_light_sampler;

pub use area_light::AreaLight;
pub use point_light::PointLight;

use crate::{
    math::Vec3,
    sampler::Sample2d,
    spectrum::sampled_spectrum::{SampledSpectrum, SampledWavelengths},
};

pub enum Lights {
    PointLight(PointLight),
    AreaLight(AreaLight),
}

pub struct SampledLight<'a> {
    light: &'a Lights,
    prob: f32, // discrete probability that it was sampled
}

impl<'a> SampledLight<'a> {
    pub fn new(light: &'a Lights, prob: f32) -> Self {
        Self { light, prob }
    }
}

pub trait Light {
    fn phi(&self, lambdas: &SampledWavelengths) -> SampledSpectrum;
    fn ltype(&self) -> LightType;
    fn sample_li(
        &self,
        ctx: &LightSampleContext,
        u: Sample2d,
        lambdas: &SampledWavelengths,
    ) -> Option<LightLiSample>;
    fn pdf_li(&self, ctx: &LightSampleContext, w_i: Vec3) -> f32;
    /// Also referred to as L(). Should only be called when intersecting a light, i.e. light has geometry to it.
    // TODO: define point 2D and 3D and vec 2d?
    fn radiance(
        &self,
        point: &Vec3,
        normal: &Vec3,
        uv: (f32, f32),
        w: &Vec3,
        lambdas: &SampledWavelengths,
    ) -> SampledSpectrum;
    // fn le(&self, origin: Vec3, dir: Vec3, lambdas: &SampledWavelengths) -> SampledSpectrum;
}

pub trait LightSampler<'a> {
    fn sample(&'a self, ctx: &LightSampleContext, u: f32) -> Option<SampledLight<'a>>;
    // fn pmf(&'a self, ctx: &LightSampleContext, light: &Lights) -> f32;
}

pub struct LightSampleContext {
    pub point: Vec3,
    pub normal: Vec3,
}

impl LightSampleContext {
    pub fn new(point: Vec3, normal: Vec3) -> Self {
        Self { point, normal }
    }
}

pub struct LightLiSample {
    pub radiance: SampledSpectrum,
    pub w_i: Vec3,
    pub pdf: f32,
}

impl LightLiSample {
    pub fn new(radiance: SampledSpectrum, w_i: Vec3, pdf: f32) -> Self {
        Self { radiance, w_i, pdf }
    }
}

pub enum LightType {
    DeltaPosition,
    DeltaDirection,
    Area,
}

impl LightType {
    pub fn is_delta(&self) -> bool {
        match self {
            Self::DeltaDirection | Self::DeltaPosition => true,
            _ => false,
        }
    }
}
