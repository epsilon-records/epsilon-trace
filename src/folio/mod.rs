use super::*;
use jpeg_encoder::{Encoder,SamplingFactor,ColorType};
fn hash(mut a:u32)->f64{
a^=a>>16;a=a.wrapping_mul(0x7feb352d);a^=a>>15;a=a.wrapping_mul(0x846ca68b);((a^(a>>16)) as f64)/4294967296.
}
fn noise(x:f64,y:f64)->f64{
let k=(x.floor() as i32 as u32).wrapping_add((y.floor() as i32 as u32).wrapping_mul(65537));
let a=x-x.floor();let b=y-y.floor();
let row=|k:u32|hash(k)*(1.-a)+hash(k.wrapping_add(1))*a;
row(k)*(1.-b)+row(k.wrapping_add(65537))*b
}
fn cloud(mut x:f64,mut y:f64)->f64{
let mut s=0.;let mut w=0.5;
for _ in 0..9{s+=w*noise(x,y);(x,y)=(1.8*x+1.1*y,1.8*y-1.1*x);w*=0.52;}s
}
fn dawn(x:f64,y:f64)->V{
let d=((x-0.21).powi(2)+(y-0.105).powi(2)).sqrt();
let haze=cloud(x*4.,y*16.);
let sun=v(1.,0.46,0.18);
let mut c=v(0.35,0.51,0.72)*y.max(0.)*4.+sun*((-6.*y).exp()+0.03/(d*d+0.002)+if d<0.014{25.}else{0.})*(0.6+haze);
for i in 0..10{
let z=i as f64;
let h=0.115-z*0.036+0.24*(cloud(x*3.+z*25.,z)-0.58)+0.05*(x*9.+z*3.).sin();
let tree=0.0015*(1.+z)*noise(x*1500./(z+1.),z)*(0.65+0.35*noise(x*3300.,y*800.));
if y<h+tree{
let fog=(1.-z*0.099).powi(2)*(1.+(h-y)*7.)*(0.48+haze);
c=v(0.005,0.013,0.021)*(0.6+noise(x*1200.,y*400.))+fog*(v(0.24,0.29,0.39)+sun*1.6*(-4.*d).exp());
}
}c
}
fn curve(x:f64)->u8{(255.*((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14)).clamp(0.,1.).powf(1./2.2)).round() as u8}
pub fn run(){
let a:Vec<_>=std::env::args().collect();
let id:usize=a[1].parse().unwrap();let w:usize=a[2].parse().unwrap();let n:usize=a[3].parse().unwrap();let h=w*9/16;
let mut data=vec![0;w*h*3];
data.par_chunks_mut(3).enumerate().for_each(|(i,p)|{
let mut c=V::ZERO;
for j in 0..n*n{
let x=((i%w)as f64+((j%n)as f64+0.5)/n as f64)/w as f64-0.5;
let y=0.28125-((i/w)as f64+((j/n)as f64+0.5)/n as f64)/w as f64;
c+=match id{0=>dawn(x,y),_=>unreachable!()};
}
p.copy_from_slice(&(c/(n*n)as f64).to_array().map(curve));
});
let mut enc=Encoder::new_file(&a[4],98).unwrap();enc.set_sampling_factor(SamplingFactor::F_1_1);enc.encode(&data,w as u16,h as u16,ColorType::Rgb).unwrap();
validate_jpeg(&std::fs::read(&a[4]).unwrap(),w as u16,h as u16).unwrap()
}
