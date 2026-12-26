use camera::Camera;
use image::RgbImage;
use light::PointLight;
use math::Vec3;
use objects::{Circle, Object, Triangle};

use crate::{
    bxdf::{
        Bxdfs, conductor_bxdf::ConductorBxdf, dielectric_bxdf::DielectricBxdf,
        diffuse_bxdf::DiffuseBxdf, trowbridge_reitz_distribution::TrowbridgeReitzDistribution,
    },
    light::{AreaLight, LightSampler, LightSamplers, Lights, UniformLightSampler},
    spectrum::{
        densely_sampled_spectrum::DenselySampledSpectrum,
        piecewise_linear_spectrum::PiecewiseLinearSpectrum,
        sampled_spectrum::{SampledSpectrum, SampledWavelengths},
    },
};

mod bxdf;
mod camera;
mod integrator;
mod light;
mod math;
mod objects;
mod sampler;
mod spectrum;

fn main() {
    let mut img = RgbImage::new(1600, 900);

    let dielectric = DielectricBxdf::new(TrowbridgeReitzDistribution::zero(), 1.6);
    let conductor = ConductorBxdf::new(
        TrowbridgeReitzDistribution::zero(),
        SampledSpectrum::new([0.1, 0.3, 1.4, 0.0]),
        SampledSpectrum::new([3.1, 2.8, 2.0, 0.0]),
    );
    let diffuse = DiffuseBxdf::new(SampledSpectrum::new([0.4, 0.2, 0.76, 0.0]));
    let lambdas = SampledWavelengths::sample_uniform(rand::random(), None, None);
    let piecewise_spec =
        PiecewiseLinearSpectrum::new(vec![400., 500., 600., 700.], vec![0.85, 0.43, 0.16, 0.52]);

    let objects = vec![
        // Object::Circle(Circle::from_color(
        //     Vec3::new(2.0, -1.0, -6.0),
        //     2.0,
        //     Bxdfs::Dielectric(dielectric),
        // )),
        Object::Circle(Circle::from_color(
            Vec3::new(-4.0, 5.0, -7.0),
            2.0,
            Bxdfs::Diffuse(diffuse),
        )),
        Object::Triangle(Triangle::from_color(
            Vec3::new(-4.5, -3.0, -9.0),
            Vec3::new(2.0, -3.0, -10.0),
            Vec3::new(-3.5, 1.5, -11.0),
            SampledSpectrum::new([0.4, 0.2, 0.76, 0.0]),
        )),
    ];

    let tri_spec = PiecewiseLinearSpectrum::new(vec![500.0, 600.0, 700.0], vec![1.0, 1.0, 1.0]);
    let lights = vec![
        Lights::PointLight(PointLight::new(
            Vec3::new(-2.3, -12.0, -3.0),
            1.0,
            &piecewise_spec,
        )),
        Lights::PointLight(PointLight::new(
            Vec3::new(-1.3, 22.0, 10.0),
            1.0,
            &piecewise_spec,
        )),
        Lights::AreaLight(AreaLight::new(
            Triangle::from_color(
                Vec3::new(-6.0, -8.0, -8.0),
                Vec3::new(4.0, -8.0, -10.0),
                Vec3::new(-2.5, -8.0, -12.0),
                SampledSpectrum::new([1.0, 1.0, 1.0, 1.0]),
            ),
            0.0,
            &tri_spec,
            0.7,
        )),
    ];

    let light_sampler = LightSamplers::Uniform(UniformLightSampler::new(&lights));

    let camera = Camera::new(
        Vec3::empty_vec(),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
        90_f64.to_radians(),
        5,
    );

    camera.render(&objects, &light_sampler, &lambdas, &mut img);

    img.save("20261226_light_sample_1.png").unwrap();
}
