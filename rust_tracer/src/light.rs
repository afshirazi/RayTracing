mod area_light;
mod point_light;
mod uniform_light_sampler;

pub use area_light::AreaLight;
pub use point_light::PointLight;

pub use uniform_light_sampler::UniformLightSampler;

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
    pub light: &'a Lights,
    pub prob: f32, // discrete probability that it was sampled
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

impl Light for Lights {
    fn phi(&self, lambdas: &SampledWavelengths) -> SampledSpectrum {
        match self {
            Lights::PointLight(point_light) => point_light.phi(lambdas),
            Lights::AreaLight(area_light) => area_light.phi(lambdas),
        }
    }

    fn ltype(&self) -> LightType {
        match self {
            Lights::PointLight(point_light) => point_light.ltype(),
            Lights::AreaLight(area_light) => area_light.ltype(),
        }
    }

    fn sample_li(
        &self,
        ctx: &LightSampleContext,
        u: Sample2d,
        lambdas: &SampledWavelengths,
    ) -> Option<LightLiSample> {
        match self {
            Lights::PointLight(point_light) => point_light.sample_li(ctx, u, lambdas),
            Lights::AreaLight(area_light) => area_light.sample_li(ctx, u, lambdas),
        }
    }

    fn pdf_li(&self, ctx: &LightSampleContext, w_i: Vec3) -> f32 {
        match self {
            Lights::PointLight(point_light) => point_light.pdf_li(ctx, w_i),
            Lights::AreaLight(area_light) => area_light.pdf_li(ctx, w_i),
        }
    }

    fn radiance(
        &self,
        _point: &Vec3,
        _normal: &Vec3,
        _uv: (f32, f32),
        _w: &Vec3,
        lambdas: &SampledWavelengths,
    ) -> SampledSpectrum {
        match self {
            Lights::PointLight(point_light) => point_light.phi(lambdas),
            Lights::AreaLight(area_light) => area_light.phi(lambdas),
        }
    }
}

pub trait LightSampler<'a> {
    fn sample(&'a self, ctx: &LightSampleContext, u: f32) -> Option<SampledLight<'a>>;
    // fn pmf(&'a self, ctx: &LightSampleContext, light: &Lights) -> f32;
}
pub enum LightSamplers<'a> {
    Uniform(UniformLightSampler<'a>),
}

impl<'a> LightSampler<'a> for LightSamplers<'a> {
    fn sample(&'a self, ctx: &LightSampleContext, u: f32) -> Option<SampledLight<'a>> {
        match self {
            LightSamplers::Uniform(uls) => uls.sample(ctx, u),
        }
    }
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
