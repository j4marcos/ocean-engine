//! Recent glibc re-versioned a few single-precision functions, so a library built on a new system
//! would not load on an older one. These definitions win at link time and use the old f64 versions.
#[no_mangle]
extern "C" fn atan2f(y: f32, x: f32) -> f32 { (y as f64).atan2(x as f64) as f32 }
#[no_mangle]
extern "C" fn asinf(x: f32) -> f32 { (x as f64).asin() as f32 }
#[no_mangle]
extern "C" fn hypotf(x: f32, y: f32) -> f32 { let (x, y) = (x as f64, y as f64); (x * x + y * y).sqrt() as f32 }
