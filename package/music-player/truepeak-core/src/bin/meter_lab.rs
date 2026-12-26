#![feature(portable_simd)]
//! Temporary lab comparing SIMD block filters against the cubic meter.
use std::hint::black_box;
use std::simd::f32x4;
use std::time::Instant;
use truepeak_core::TruePeakMeter;

fn cubic_peak(samples: &[f32], channels: usize) -> f32 {
    if channels == 0 { return 0.0; }
    let mut win = vec![[0.0f32; 4]; channels];
    let mut filled = vec![0usize; channels];
    let mut cursor = 0usize;
    let mut peak = 0.0f32;
    let half = 1.0f32 / 2.0;
    let quarter = half / 2.0;
    let three_quarters = half + quarter;
    for &sample in samples {
        let channel = cursor;
        let window = win[channel];
        let shifted = [window[1], window[2], window[3], sample];
        win[channel] = shifted;
        filled[channel] = (filled[channel] + 1).min(4);
        let mut local = sample.abs();
        if filled[channel] == 4 {
            for t in [quarter, half, three_quarters] {
                let t2 = t * t;
                let t3 = t2 * t;
                let p0 = shifted[0]; let p1 = shifted[1]; let p2 = shifted[2]; let p3 = shifted[3];
                let value = half * (2.0 * p1 + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - 3.0 * p2 + p3 - p0) * t3);
                local = local.max(value.abs());
            }
        }
        peak = peak.max(local);
        cursor = (cursor + 1) % channels;
    }
    return peak;
}

fn mastered(rate: u32, channels: usize, frames: usize) -> Vec<f32> {
    let mut signal = vec![0.0f32; frames * channels];
    for frame in 0..frames {
        let time = frame as f64 / f64::from(rate);
        for channel in 0..channels {
            let phase = channel as f64 * 0.17;
            let mut low = 0.0f64;
            for harmonic in 1..=12 {
                low += ((harmonic as f64) * (2.0 * std::f64::consts::PI * 110.0 * time + phase)
                    + harmonic as f64 * 0.3).sin() / harmonic as f64;
            }
            let limited = ((low * 0.9 * 2.2).tanh()) / 0.975;
            let value = limited.max(-0.95).min(0.95) * 0.99;
            signal[frame * channels + channel] = value as f32;
        }
    }
    return signal;
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    return values[values.len() / 2];
}

// 4 phases x 44 taps, Kaiser beta 3.0, delay 21
const C4_44B3_H: usize = 21;
const C4_44B3_T: usize = 44;
const C4_44B3_PAIRS: usize = 22;
const C4_44B3_PLUS: [[f32; 4]; 22] = [
    [-0.0023746339, -0.0033577959, 0.0, 0.0],
    [0.0029760642, 0.0042087359, 0.0, 0.0],
    [-0.0036611577, -0.0051780388, 0.0, 0.0],
    [0.004439079, 0.0062786585, 0.0, 0.0],
    [-0.0053207133, -0.0075259765, 0.0, 0.0],
    [0.0063192482, 0.0089386237, 0.0, 0.0],
    [-0.0074509882, -0.010539628, 0.0, 0.0],
    [0.0087365116, 0.012358043, 0.0, 0.0],
    [-0.010202347, -0.014431311, 0.0, 0.0],
    [0.011883459, 0.016808759, 0.0, 0.0],
    [-0.013827043, -0.019556932, 0.0, 0.0],
    [0.016098482, 0.022767958, 0.0, 0.0],
    [-0.018791095, -0.026573218, 0.0, 0.0],
    [0.022042784, 0.031166636, 0.0, 0.0],
    [-0.026066075, -0.036846615, 0.0, 0.0],
    [0.031206074, 0.044096649, 0.0, 0.0],
    [-0.038062277, -0.053753867, 0.0, 0.0],
    [0.047775006, 0.067402272, 0.0, 0.0],
    [-0.062813317, -0.088440047, 0.0, 0.0],
    [0.089723959, 0.12570834, 0.0, 0.0],
    [-0.15381562, -0.21163507, 0.0, 0.0],
    [0.6011846, 0.63810382, 0.0, 0.0],
];
const C4_44B3_MINUS: [[f32; 4]; 22] = [
    [-0.00014054, 0.0, 0.0, 0.0],
    [0.00016041978, 0.0, 0.0, 0.0],
    [-0.00018241171, 0.0, 0.0, 0.0],
    [0.00020688688, 0.0, 0.0, 0.0],
    [-0.00023433926, 0.0, 0.0, 0.0],
    [0.0002654333, 0.0, 0.0, 0.0],
    [-0.00030107341, 0.0, 0.0, 0.0],
    [0.00034250784, 0.0, 0.0, 0.0],
    [-0.0003914881, 0.0, 0.0, 0.0],
    [0.00045052067, 0.0, 0.0, 0.0],
    [-0.00052327808, 0.0, 0.0, 0.0],
    [0.00061529609, 0.0, 0.0, 0.0],
    [-0.00073521026, 0.0, 0.0, 0.0],
    [0.0008970679, 0.0, 0.0, 0.0],
    [-0.0011249353, 0.0, 0.0, 0.0],
    [0.0014628314, 0.0, 0.0, 0.0],
    [-0.0019983981, 0.0, 0.0, 0.0],
    [0.0029272793, 0.0, 0.0, 0.0],
    [-0.0047636784, 0.0, 0.0, 0.0],
    [0.0092523616, 0.0, 0.0, 0.0],
    [-0.025917884, 0.0, 0.0, 0.0],
    [0.30087524, 0.0, 0.0, 0.0],
];
fn C4_44B3_load(work: &[f32], index: usize) -> f32x4 {
    let values: [f32; 4] = work[index..index + 4].try_into().unwrap();
    return f32x4::from_array(values);
}
fn C4_44B3_channel(work: &[f32], count: usize) -> f32 {
    let mut peak = 0.0f32;
    for index in 0..count { peak = peak.max(work[21 + index].abs()); }
    let mut start = 0usize;
    while start < count {
        let lanes = (count - start).min(4);
        let mut p0 = f32x4::splat(0.0);
        let mut p1 = f32x4::splat(0.0);
        let mut m0 = f32x4::splat(0.0);
        for a in 0..22 {
            let j = 43 - a;
            let ap = C4_44B3_PLUS[a];
            let am = C4_44B3_MINUS[a];
            let xa = C4_44B3_load(work, 43 + start - a);
            let xj = C4_44B3_load(work, 43 + start - j);
            let sp = xa + xj;
            let sm = xa - xj;
            p0 += sp * f32x4::splat(ap[0]);
            p1 += sp * f32x4::splat(ap[1]);
            m0 += sm * f32x4::splat(am[0]);
        }
        let values = [
            (p0 + m0).to_array(),
            (p0 - m0).to_array(),
            p1.to_array(),
        ];
        for lane in 0..lanes {
            for phase in 0..3 {
                peak = peak.max(values[phase][lane].abs());
            }
        }
        start += lanes;
    }
    return peak;
}

// 4 phases x 48 taps, Kaiser beta 3.0, delay 23
const C4_48B3_H: usize = 23;
const C4_48B3_T: usize = 48;
const C4_48B3_PAIRS: usize = 24;
const C4_48B3_PLUS: [[f32; 4]; 24] = [
    [-0.002154612, -0.0030469314, 0.0, 0.0],
    [0.002654271, 0.003753875, 0.0, 0.0],
    [-0.0032175369, -0.0045508082, 0.0, 0.0],
    [0.0038507016, 0.0054466258, 0.0, 0.0],
    [-0.004561103, -0.0064516993, 0.0, 0.0],
    [0.0053574418, 0.0075783248, 0.0, 0.0],
    [-0.0062502109, -0.0088413272, 0.0, 0.0],
    [0.0072522834, 0.010258891, 0.0, 0.0],
    [-0.0083797318, -0.011853713, 0.0, 0.0],
    [0.0096529885, 0.013654639, 0.0, 0.0],
    [-0.011098525, -0.015699029, 0.0, 0.0],
    [0.012751341, 0.018036253, 0.0, 0.0],
    [-0.014658753, -0.020733025, 0.0, 0.0],
    [0.016886357, 0.023881768, 0.0, 0.0],
    [-0.019527768, -0.027614272, 0.0, 0.0],
    [0.022721265, 0.032124981, 0.0, 0.0],
    [-0.026679815, -0.037712904, 0.0, 0.0],
    [0.031749026, 0.044862207, 0.0, 0.0],
    [-0.038528916, -0.054410706, 0.0, 0.0],
    [0.048160303, 0.067942994, 0.0, 0.0],
    [-0.06311256, -0.088857482, 0.0, 0.0],
    [0.089932094, 0.12599428, 0.0, 0.0],
    [-0.15392403, -0.21177453, 0.0, 0.0],
    [0.60112549, 0.63801159, 0.0, 0.0],
];
const C4_48B3_MINUS: [[f32; 4]; 24] = [
    [-0.00011740852, 0.0, 0.0, 0.0],
    [0.00013259164, 0.0, 0.0, 0.0],
    [-0.00014923703, 0.0, 0.0, 0.0],
    [0.00016757341, 0.0, 0.0, 0.0],
    [-0.00018789751, 0.0, 0.0, 0.0],
    [0.00021059754, 0.0, 0.0, 0.0],
    [-0.00023618617, 0.0, 0.0, 0.0],
    [0.00026534793, 0.0, 0.0, 0.0],
    [-0.00029900839, 0.0, 0.0, 0.0],
    [0.00033843776, 0.0, 0.0, 0.0],
    [-0.00038541001, 0.0, 0.0, 0.0],
    [0.00044245422, 0.0, 0.0, 0.0],
    [-0.00051326529, 0.0, 0.0, 0.0],
    [0.00060340071, 0.0, 0.0, 0.0],
    [-0.00072151661, 0.0, 0.0, 0.0],
    [0.00088167898, 0.0, 0.0, 0.0],
    [-0.0011079699, 0.0, 0.0, 0.0],
    [0.0014444191, 0.0, 0.0, 0.0],
    [-0.00197867, 0.0, 0.0, 0.0],
    [0.0029063475, 0.0, 0.0, 0.0],
    [-0.0047415783, 0.0, 0.0, 0.0],
    [0.0092288364, 0.0, 0.0, 0.0],
    [-0.025891032, 0.0, 0.0, 0.0],
    [0.30080048, 0.0, 0.0, 0.0],
];
fn C4_48B3_load(work: &[f32], index: usize) -> f32x4 {
    let values: [f32; 4] = work[index..index + 4].try_into().unwrap();
    return f32x4::from_array(values);
}
fn C4_48B3_channel(work: &[f32], count: usize) -> f32 {
    let mut peak = 0.0f32;
    for index in 0..count { peak = peak.max(work[23 + index].abs()); }
    let mut start = 0usize;
    while start < count {
        let lanes = (count - start).min(4);
        let mut p0 = f32x4::splat(0.0);
        let mut p1 = f32x4::splat(0.0);
        let mut m0 = f32x4::splat(0.0);
        for a in 0..24 {
            let j = 47 - a;
            let ap = C4_48B3_PLUS[a];
            let am = C4_48B3_MINUS[a];
            let xa = C4_48B3_load(work, 47 + start - a);
            let xj = C4_48B3_load(work, 47 + start - j);
            let sp = xa + xj;
            let sm = xa - xj;
            p0 += sp * f32x4::splat(ap[0]);
            p1 += sp * f32x4::splat(ap[1]);
            m0 += sm * f32x4::splat(am[0]);
        }
        let values = [
            (p0 + m0).to_array(),
            (p0 - m0).to_array(),
            p1.to_array(),
        ];
        for lane in 0..lanes {
            for phase in 0..3 {
                peak = peak.max(values[phase][lane].abs());
            }
        }
        start += lanes;
    }
    return peak;
}

// 6 phases x 32 taps, Kaiser beta 3.0, delay 15
const C6_32B3_H: usize = 15;
const C6_32B3_T: usize = 32;
const C6_32B3_PAIRS: usize = 16;
const C6_32B3_PLUS: [[f32; 4]; 16] = [
    [-0.0024179855, -0.004184034, -0.0048299753, 0.0],
    [0.0032638268, 0.0056497289, 0.006522746, 0.0],
    [-0.0042729981, -0.0073983576, -0.0085422508, 0.0],
    [0.0054720538, 0.0094757962, 0.01094142, 0.0],
    [-0.0068955781, -0.011941741, -0.013789109, 0.0],
    [0.0085903921, 0.014876926, 0.017178408, 0.0],
    [-0.010622472, -0.018394977, -0.021240276, 0.0],
    [0.013088819, 0.022662687, 0.02616685, 0.0],
    [-0.01613894, -0.02793659, -0.032253438, 0.0],
    [0.020016408, 0.034633407, 0.039979274, 0.0],
    [-0.025146545, -0.043477637, -0.050176323, 0.0],
    [0.032343829, 0.05584707, 0.064423055, 0.0],
    [-0.043388123, -0.074716046, -0.08611306, 0.0],
    [0.063074387, 0.10789969, 0.12408796, 0.0],
    [-0.1107116, -0.18476617, -0.21080128, 0.0],
    [0.57374453, 0.62177024, 0.638446, 0.0],
];
const C6_32B3_MINUS: [[f32; 4]; 16] = [
    [-0.00025696113, -0.00022278842, 0.0, 0.0],
    [0.00030757911, 0.00026667244, 0.0, 0.0],
    [-0.00036601001, -0.00031732448, 0.0, 0.0],
    [0.00043440994, 0.00037660994, 0.0, 0.0],
    [-0.00051602206, -0.00044733389, 0.0, 0.0],
    [0.00061584042, 0.00053381409, 0.0, 0.0],
    [-0.00074178448, -0.00064289392, 0.0, 0.0],
    [0.00090689257, 0.00078583184, 0.0, 0.0],
    [-0.0011336918, -0.00098205993, 0.0, 0.0],
    [0.0014636254, 0.0012672748, 0.0, 0.0],
    [-0.0019795527, -0.0017126866, 0.0, 0.0],
    [0.0028671075, 0.0024772561, 0.0, 0.0],
    [-0.0046163596, -0.0039779358, 0.0, 0.0],
    [0.0089039146, 0.0076218781, 0.0, 0.0],
    [-0.025103217, -0.020963902, 0.0, 0.0],
    [0.38300034, 0.20769398, 0.0, 0.0],
];
fn C6_32B3_load(work: &[f32], index: usize) -> f32x4 {
    let values: [f32; 4] = work[index..index + 4].try_into().unwrap();
    return f32x4::from_array(values);
}
fn C6_32B3_channel(work: &[f32], count: usize) -> f32 {
    let mut peak = 0.0f32;
    for index in 0..count { peak = peak.max(work[15 + index].abs()); }
    let mut start = 0usize;
    while start < count {
        let lanes = (count - start).min(4);
        let mut p0 = f32x4::splat(0.0);
        let mut p1 = f32x4::splat(0.0);
        let mut p2 = f32x4::splat(0.0);
        let mut m0 = f32x4::splat(0.0);
        let mut m1 = f32x4::splat(0.0);
        for a in 0..16 {
            let j = 31 - a;
            let ap = C6_32B3_PLUS[a];
            let am = C6_32B3_MINUS[a];
            let xa = C6_32B3_load(work, 31 + start - a);
            let xj = C6_32B3_load(work, 31 + start - j);
            let sp = xa + xj;
            let sm = xa - xj;
            p0 += sp * f32x4::splat(ap[0]);
            p1 += sp * f32x4::splat(ap[1]);
            p2 += sp * f32x4::splat(ap[2]);
            m0 += sm * f32x4::splat(am[0]);
            m1 += sm * f32x4::splat(am[1]);
        }
        let values = [
            (p0 + m0).to_array(),
            (p0 - m0).to_array(),
            (p1 + m1).to_array(),
            (p1 - m1).to_array(),
            p2.to_array(),
        ];
        for lane in 0..lanes {
            for phase in 0..5 {
                peak = peak.max(values[phase][lane].abs());
            }
        }
        start += lanes;
    }
    return peak;
}

// 6 phases x 36 taps, Kaiser beta 3.0, delay 17
const C6_36B3_H: usize = 17;
const C6_36B3_T: usize = 36;
const C6_36B3_PAIRS: usize = 18;
const C6_36B3_PLUS: [[f32; 4]; 18] = [
    [-0.0021094807, -0.0036514098, -0.0042155685, 0.0],
    [0.0027640787, 0.0047857788, 0.0055257008, 0.0],
    [-0.0035305605, -0.0061139943, -0.0070596995, 0.0],
    [0.0044245805, 0.0076631239, 0.0088488031, 0.0],
    [-0.0054657388, -0.0094670372, -0.010932092, 0.0],
    [0.0066793278, 0.011569412, 0.013359954, 0.0],
    [-0.0080990131, -0.014028339, -0.016199384, 0.0],
    [0.0097710671, 0.016923588, 0.019542351, 0.0],
    [-0.011761305, -0.020368485, -0.023519462, 0.0],
    [0.014166961, 0.0245302, 0.028323278, 0.0],
    [-0.017138163, -0.029666308, -0.034250293, 0.0],
    [0.020919482, 0.036195189, 0.041781631, 0.0],
    [-0.025937562, -0.044843529, -0.051751735, 0.0],
    [0.033008466, 0.05699165, 0.065741916, 0.0],
    [-0.043913728, -0.075616341, -0.08714841, 0.0],
    [0.063449569, 0.10853377, 0.1248136, 0.0],
    [-0.11092319, -0.18510517, -0.21118166, 0.0],
    [0.57369521, 0.62166791, 0.63832108, 0.0],
];
const C6_36B3_MINUS: [[f32; 4]; 18] = [
    [-0.00020090072, -0.00017416766, 0.0, 0.0],
    [0.00023589194, 0.0002045017, 0.0, 0.0],
    [-0.00027557402, -0.00023889975, 0.0, 0.0],
    [0.00032103674, 0.00027830506, 0.0, 0.0],
    [-0.00037383786, -0.00032406562, 0.0, 0.0],
    [0.00043624248, 0.0003781411, 0.0, 0.0],
    [-0.00051161319, -0.00044343973, 0.0, 0.0],
    [0.00060507094, 0.00052438865, 0.0, 0.0],
    [-0.00072466629, -0.00062794384, 0.0, 0.0],
    [0.00088356913, 0.0007654761, 0.0, 0.0],
    [-0.0011044344, -0.00095652529, 0.0, 0.0],
    [0.0014288242, 0.0012368853, 0.0, 0.0],
    [-0.0019396991, -0.001677843, 0.0, 0.0],
    [0.0028227606, 0.0024383923, 0.0, 0.0],
    [-0.0045680639, -0.0039354077, 0.0, 0.0],
    [0.0088519183, 0.0075755675, 0.0, 0.0],
    [-0.025045729, -0.020910829, 0.0, 0.0],
    [0.3828617, 0.20756804, 0.0, 0.0],
];
fn C6_36B3_load(work: &[f32], index: usize) -> f32x4 {
    let values: [f32; 4] = work[index..index + 4].try_into().unwrap();
    return f32x4::from_array(values);
}
fn C6_36B3_channel(work: &[f32], count: usize) -> f32 {
    let mut peak = 0.0f32;
    for index in 0..count { peak = peak.max(work[17 + index].abs()); }
    let mut start = 0usize;
    while start < count {
        let lanes = (count - start).min(4);
        let mut p0 = f32x4::splat(0.0);
        let mut p1 = f32x4::splat(0.0);
        let mut p2 = f32x4::splat(0.0);
        let mut m0 = f32x4::splat(0.0);
        let mut m1 = f32x4::splat(0.0);
        for a in 0..18 {
            let j = 35 - a;
            let ap = C6_36B3_PLUS[a];
            let am = C6_36B3_MINUS[a];
            let xa = C6_36B3_load(work, 35 + start - a);
            let xj = C6_36B3_load(work, 35 + start - j);
            let sp = xa + xj;
            let sm = xa - xj;
            p0 += sp * f32x4::splat(ap[0]);
            p1 += sp * f32x4::splat(ap[1]);
            p2 += sp * f32x4::splat(ap[2]);
            m0 += sm * f32x4::splat(am[0]);
            m1 += sm * f32x4::splat(am[1]);
        }
        let values = [
            (p0 + m0).to_array(),
            (p0 - m0).to_array(),
            (p1 + m1).to_array(),
            (p1 - m1).to_array(),
            p2.to_array(),
        ];
        for lane in 0..lanes {
            for phase in 0..5 {
                peak = peak.max(values[phase][lane].abs());
            }
        }
        start += lanes;
    }
    return peak;
}

// 6 phases x 40 taps, Kaiser beta 3.0, delay 19
const C6_40B3_H: usize = 19;
const C6_40B3_T: usize = 40;
const C6_40B3_PAIRS: usize = 20;
const C6_40B3_PLUS: [[f32; 4]; 20] = [
    [-0.0018702336, -0.0032380196, -0.0037385765, 0.0],
    [0.0023917182, 0.0041417364, 0.0047823232, 0.0],
    [-0.0029931812, -0.005184034, -0.0059861163, 0.0],
    [0.0036844515, 0.0063819165, 0.0073695833, 0.0],
    [-0.0044774763, -0.0077560438, -0.0089565685, 0.0],
    [0.0053871339, 0.0093321331, 0.010776748, 0.0],
    [-0.0064324178, -0.011142997, -0.01286798, 0.0],
    [0.0076381977, 0.013231572, 0.015279792, 0.0],
    [-0.00903791, -0.015655546, -0.01807871, 0.0],
    [0.010677798, 0.018494627, 0.021356629, 0.0],
    [-0.012623851, -0.021862427, -0.025244479, 0.0],
    [0.014973676, 0.025926742, 0.029935535, 0.0],
    [-0.017877964, -0.030946091, -0.03572737, 0.0],
    [0.021582022, 0.037340081, 0.0431025, 0.0],
    [-0.026513382, -0.045836841, -0.052897001, 0.0],
    [0.033489081, 0.057818215, 0.066693871, 0.0],
    [-0.044291604, -0.076262272, -0.087890676, 0.0],
    [0.063717697, 0.10898517, 0.12532943, 0.0],
    [-0.11107258, -0.18534163, -0.2114457, 0.0],
    [0.57364883, 0.62157371, 0.63820677, 0.0],
];
const C6_40B3_MINUS: [[f32; 4]; 20] = [
    [-0.00016136006, -0.00013987748, 0.0, 0.0],
    [0.00018655011, 0.00016171338, 0.0, 0.0],
    [-0.00021472611, -0.00018613638, 0.0, 0.0],
    [0.00024648598, 0.00021366415, 0.0, 0.0],
    [-0.00028265129, -0.00024500784, 0.0, 0.0],
    [0.00032436575, 0.00028115735, 0.0, 0.0],
    [-0.0003732462, -0.00032351177, 0.0, 0.0],
    [0.00043162093, 0.00037408528, 0.0, 0.0],
    [-0.00050291851, -0.00043584297, 0.0, 0.0],
    [0.00059232724, 0.00051326982, 0.0, 0.0],
    [-0.00070796496, -0.00061337926, 0.0, 0.0],
    [0.00086306697, 0.00074759736, 0.0, 0.0],
    [-0.0010803497, -0.00093551476, 0.0, 0.0],
    [0.0014014298, 0.0012129681, 0.0, 0.0],
    [-0.0019093102, -0.0016512718, 0.0, 0.0],
    [0.0027897105, 0.0024094151, 0.0, 0.0],
    [-0.0045326423, -0.0039041819, 0.0, 0.0],
    [0.0088141502, 0.0075418466, 0.0, 0.0],
    [-0.025003984, -0.020872051, 0.0, 0.0],
    [0.38275511, 0.20747096, 0.0, 0.0],
];
fn C6_40B3_load(work: &[f32], index: usize) -> f32x4 {
    let values: [f32; 4] = work[index..index + 4].try_into().unwrap();
    return f32x4::from_array(values);
}
fn C6_40B3_channel(work: &[f32], count: usize) -> f32 {
    let mut peak = 0.0f32;
    for index in 0..count { peak = peak.max(work[19 + index].abs()); }
    let mut start = 0usize;
    while start < count {
        let lanes = (count - start).min(4);
        let mut p0 = f32x4::splat(0.0);
        let mut p1 = f32x4::splat(0.0);
        let mut p2 = f32x4::splat(0.0);
        let mut m0 = f32x4::splat(0.0);
        let mut m1 = f32x4::splat(0.0);
        for a in 0..20 {
            let j = 39 - a;
            let ap = C6_40B3_PLUS[a];
            let am = C6_40B3_MINUS[a];
            let xa = C6_40B3_load(work, 39 + start - a);
            let xj = C6_40B3_load(work, 39 + start - j);
            let sp = xa + xj;
            let sm = xa - xj;
            p0 += sp * f32x4::splat(ap[0]);
            p1 += sp * f32x4::splat(ap[1]);
            p2 += sp * f32x4::splat(ap[2]);
            m0 += sm * f32x4::splat(am[0]);
            m1 += sm * f32x4::splat(am[1]);
        }
        let values = [
            (p0 + m0).to_array(),
            (p0 - m0).to_array(),
            (p1 + m1).to_array(),
            (p1 - m1).to_array(),
            p2.to_array(),
        ];
        for lane in 0..lanes {
            for phase in 0..5 {
                peak = peak.max(values[phase][lane].abs());
            }
        }
        start += lanes;
    }
    return peak;
}

fn fill_work(work: &mut [f32], src: &[f32], channels: usize, channel: usize, history: usize) {
    work[..history].fill(0.0);
    let frames = src.len() / channels;
    for frame in 0..frames {
        work[history + frame] = src[frame * channels + channel];
    }
}

fn main() {
    let rate = 44100u32;
    let channels = 2usize;
    let frames = 60 * rate as usize;
    let signal = mastered(rate, channels, frames);
    let mut meter = TruePeakMeter::new(channels);
    meter.feed(&signal);
    let prod_peak = meter.peak();
    let mut cubic_times = Vec::new();
    for _ in 0..9 {
        let start = Instant::now();
        let value = black_box(cubic_peak(&signal, channels));
        cubic_times.push(start.elapsed().as_secs_f64() * 1000.0);
        black_box(value);
    }
    let cubic_median = median(&mut cubic_times);
    println!("CUBIC median_ms={cubic_median:.2} prod_peak={prod_peak:.5}");
    let candidate_list = [
        ("C4_44B3", C4_44B3_channel as fn(&[f32], usize) -> f32, 44, 4),
        ("C4_48B3", C4_48B3_channel as fn(&[f32], usize) -> f32, 48, 4),
        ("C6_32B3", C6_32B3_channel as fn(&[f32], usize) -> f32, 32, 6),
        ("C6_36B3", C6_36B3_channel as fn(&[f32], usize) -> f32, 36, 6),
        ("C6_40B3", C6_40B3_channel as fn(&[f32], usize) -> f32, 40, 6),
    ];
    for (name, func, taps, phases) in candidate_list {
        let history = taps - 1;
        let mut work = vec![0.0f32; history + frames + 64];
        let mut times = Vec::new();
        let mut peak_value = 0.0f32;
        for _round in 0..9 {
            let start = Instant::now();
            let mut peak = 0.0f32;
            for channel in 0..channels {
                fill_work(&mut work, &signal, channels, channel, history);
                let value = func(&work, frames);
                peak = peak.max(value);
            }
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            peak_value = peak;
            times.push(elapsed);
        }
        let med = median(&mut times);
        let min = times.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = times.iter().cloned().fold(0.0f64, f64::max);
        println!("CAND {name} phases={phases} taps={taps} median_ms={med:.2} ratio={:.3} range=[{min:.2},{max:.2}] peak={peak_value:.5}", med / cubic_median);
    }
}
