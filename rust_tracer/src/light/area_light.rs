use std::todo;

use crate::{
    light::Light,
    math::{Vec3, sample_uniform_triangle},
    objects::{RayOps, Triangle},
    sampler::Sample2d,
    spectrum::{
        MAX_LAMBDA, MIN_LAMBDA, Spectrum,
        densely_sampled_spectrum::DenselySampledSpectrum,
        sampled_spectrum::{SampledSpectrum, SampledWavelengths},
    },
};

use super::{LightLiSample, LightSampleContext, LightType};

pub struct AreaLight {
    shape: Triangle, // TODO: only support Triangles, if other shapes added change to Object
    area: f32,
    lemit: DenselySampledSpectrum,
    scale: f32,
}

impl AreaLight {
    pub fn new(shape: Triangle, area: f32, spectrum: &impl Spectrum, scale: f32) -> Self {
        Self {
            shape,
            area,
            lemit: DenselySampledSpectrum::new(spectrum, MIN_LAMBDA as usize, MAX_LAMBDA as usize),
            scale,
        }
    }
}

impl Light for AreaLight {
    fn phi(&self, lambdas: &SampledWavelengths) -> SampledSpectrum {
        todo!()
    }

    fn ltype(&self) -> LightType {
        LightType::Area
    }

    // For now, samples the shape according to `u`. TODO: implement spherical triangle sampling
    fn sample_li(
        &self,
        ctx: &LightSampleContext,
        u: Sample2d,
        lambdas: &SampledWavelengths,
    ) -> Option<LightLiSample> {
        // 0 is point on shape/triangle, 1 is normal, and 2 is PDF of sampled point
        let (p, n, pdf_area) = self.shape.sample(u);
        let w_i = (&p - &ctx.point).norm();
        let emitted_light = self.radiance(&p, &n, (0.0, 0.0), &-&w_i, lambdas);
        let pdf = pdf_area * Vec3::euclid_dist_sq(&p, &ctx.point) / &n.dot(&-&w_i).abs();
        match emitted_light.is_zero() {
            true => None,
            false => Some(LightLiSample::new(emitted_light, w_i, pdf)),
        }
    }

    fn pdf_li(&self, ctx: &LightSampleContext, w_i: Vec3) -> f32 {
        todo!()
    }

    fn radiance(
        &self,
        _: &Vec3,
        normal: &Vec3,
        _: (f32, f32),
        w: &Vec3,
        lambdas: &SampledWavelengths,
    ) -> SampledSpectrum {
        if normal.dot(w) < 0.0 {
            SampledSpectrum::filled(0.0)
        } else {
            self.scale * &self.lemit.sample(lambdas)
        }
    }
}
