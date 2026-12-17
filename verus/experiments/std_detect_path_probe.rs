#![feature(stdarch_internal)]

extern crate std_detect;

pub fn detectors() -> [bool; 4] {
    [
        std_detect::detect::__is_feature_detected::sse(),
        std_detect::detect::__is_feature_detected::avx2(),
        std_detect::detect::__is_feature_detected::bmi1(),
        std_detect::detect::__is_feature_detected::bmi2(),
    ]
}
