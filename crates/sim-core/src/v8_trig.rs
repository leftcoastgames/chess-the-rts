//! v8_trig.rs
//! Produces: Math.atan2 / Math.sin / Math.cos exactly as Node's V8 computes
//! them — transliterations of `v8::base::ieee754` (fdlibm-derived, V8 project
//! modifications included) from `src/base/ieee754.cc` at tag 13.6.233.17, the
//! V8 inside Node v24.23.0.  glibc's implementations disagree on ~13% of
//! engine-range atan2 inputs by 1 ulp (measured), which is enough to diverge a
//! member's velocity on the very first tick — so the port answers to V8, not
//! to the platform (decision D9).
//! Consumes: movement.rs, anchor.rs, lattice.rs, routes.rs, math.rs.
//! PARITY: oracle fixtures `tests/reference/trig/` (every trig call the live
//! engine makes in the pinned fixtures' first ticks) plus a random battery
//! (`tests/trig_parity.rs`).  The V8 source is Apache-2.0 (with LLVM
//! exception) and fdlibm (permissive); both notices preserved below.

// The fdlibm source is the spec, transliterated line for line — clippy's
// style preferences do not apply: the long constants ARE the documentation
// of the exact values (excessive_precision, approx_constant), `x - x` is the
// C idiom for NaN propagation (eq_op), and the loop/paren shapes mirror the C
#![allow(clippy::excessive_precision)]
#![allow(clippy::approx_constant)]
#![allow(clippy::eq_op)]
#![allow(clippy::explicit_counter_loop)]
#![allow(clippy::double_parens)]

// ---- upstream notices (required attribution) -------------------------------
// The following is adapted from fdlibm (http://www.netlib.org/fdlibm).
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunSoft, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================
//
// The original source code covered by the above license above has been
// modified significantly by Google Inc.
// Copyright 2016 the V8 project authors. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License"); you may not
// use this file except in compliance with the License.  You may obtain a copy
// at http://www.apache.org/licenses/LICENSE-2.0

#[inline]
fn high_word(x: f64) -> i32 {
    ((x.to_bits() >> 32) as u32) as i32
}

#[inline]
fn low_word(x: f64) -> u32 {
    x.to_bits() as u32
}

/// C `scalbn` — x * 2^n, exact scaling in 2^512 chunks (engine-range exponents
/// never approach the subnormal/overflow edges; the chunked form keeps every
/// intermediate exact).
fn scalbn(x: f64, n: i32) -> f64 {
    const P512: f64 = f64::from_bits(((512 + 1023) as u64) << 52); // 2^512
    const M512: f64 = f64::from_bits(((-512 + 1023) as u64) << 52); // 2^-512
    let mut x = x;
    let mut n = n;
    while n > 512 {
        x *= P512;
        n -= 512;
    }
    while n < -512 {
        x *= M512;
        n += 512;
    }
    x * f64::from_bits(((n + 1023) as u64) << 52)
}

/// ieee754.cc __kernel_sin — sine on [-pi/4, pi/4]; y is the tail of x, iy
/// says whether y is nonzero.
fn kernel_sin(x: f64, y: f64, iy: i32) -> f64 {
    const HALF: f64 = 5.00000000000000000000e-01;
    const S1: f64 = -1.66666666666666324348e-01;
    const S2: f64 = 8.33333333332248946124e-03;
    const S3: f64 = -1.98412698298579493134e-04;
    const S4: f64 = 2.75573137070700676789e-06;
    const S5: f64 = -2.50507602534068634195e-08;
    const S6: f64 = 1.58969099521155010221e-10;

    let ix = high_word(x) & 0x7FFFFFFF;
    if ix < 0x3E400000 && x as i32 == 0 {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
    if iy == 0 {
        x + v * (S1 + z * r)
    } else {
        x - ((z * (HALF * y - v * r) - y) - v * S1)
    }
}

/// ieee754.cc __kernel_cos — cosine on [-pi/4, pi/4]; y is the tail of x.
fn kernel_cos(x: f64, y: f64) -> f64 {
    const ONE: f64 = 1.00000000000000000000e+00;
    const C1: f64 = 4.16666666666666019037e-02;
    const C2: f64 = -1.38888888888741095749e-03;
    const C3: f64 = 2.48015872894767294178e-05;
    const C4: f64 = -2.75573143513906633035e-07;
    const C5: f64 = 2.08757232129817482790e-09;
    const C6: f64 = -1.13596475577881948265e-11;

    let ix = high_word(x) & 0x7FFFFFFF;
    if ix < 0x3E400000 && x as i32 == 0 {
        return ONE;
    }
    let z = x * x;
    let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
    if ix < 0x3FD33333 {
        ONE - (0.5 * z - (z * r - x * y))
    } else {
        let qx = if ix > 0x3FE90000 {
            0.28125
        } else {
            // INSERT_WORDS(qx, ix - 0x00200000, 0): x/4
            f64::from_bits(((ix - 0x00200000) as u32 as u64) << 32)
        };
        let iz = 0.5 * z - qx;
        let a = ONE - qx;
        a - (iz - (z * r - x * y))
    }
}
/// ieee754.cc __ieee754_rem_pio2 — return n and y[0]+y[1] = x - n*pi/2 with
/// |y| <= pi/2.
fn rem_pio2(x: f64, y: &mut [f64; 2]) -> i32 {
    #[rustfmt::skip]
    const TWO_OVER_PI: [i32; 66] = [
        0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C,
        0x439041, 0xFE5163, 0xABDEBB, 0xC561B7, 0x246E3A, 0x424DD2, 0xE00649,
        0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129, 0xA73EE8, 0x8235F5, 0x2EBB44,
        0x84E99C, 0x7026B4, 0x5F7E41, 0x3991D6, 0x398353, 0x39F49C, 0x845F8B,
        0xBDF928, 0x3B1FF8, 0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D,
        0x367ECF, 0x27CB09, 0xB74F46, 0x3F669E, 0x5FEA2D, 0x7527BA, 0xC7EBE5,
        0xF17B3D, 0x0739F7, 0x8A5292, 0xEA6BFB, 0x5FB11F, 0x8D5D08, 0x560330,
        0x46FC7B, 0x6BABF0, 0xCFBC20, 0x9AF436, 0x1DA9E3, 0x91615E, 0xE61B08,
        0x659985, 0x5F14A0, 0x68408D, 0xFFD880, 0x4D7327, 0x310606, 0x1556CA,
        0x73A8C9, 0x60E27B, 0xC08C6B,
    ];
    #[rustfmt::skip]
    const NPIO2_HW: [i32; 32] = [
        0x3FF921FB, 0x400921FB, 0x4012D97C, 0x401921FB, 0x401F6A7A, 0x4022D97C,
        0x4025FDBB, 0x402921FB, 0x402C463A, 0x402F6A7A, 0x4031475C, 0x4032D97C,
        0x40346B9C, 0x4035FDBB, 0x40378FDB, 0x403921FB, 0x403AB41B, 0x403C463A,
        0x403DD85A, 0x403F6A7A, 0x40407E4C, 0x4041475C, 0x4042106C, 0x4042D97C,
        0x4043A28C, 0x40446B9C, 0x404534AC, 0x4045FDBB, 0x4046C6CB, 0x40478FDB,
        0x404858EB, 0x404921FB,
    ];
    const HALF: f64 = 5.00000000000000000000e-01;
    const TWO24: f64 = 1.67772160000000000000e+07;
    const INVPIO2: f64 = 6.36619772367581382433e-01;
    const PIO2_1: f64 = 1.57079632673412561417e+00;
    const PIO2_1T: f64 = 6.07710050650619224932e-11;
    const PIO2_2: f64 = 6.07710050630396597660e-11;
    const PIO2_2T: f64 = 2.02226624879595063154e-21;
    const PIO2_3: f64 = 2.02226624871116645580e-21;
    const PIO2_3T: f64 = 8.47842766036889956997e-32;

    let mut z;
    let hx = high_word(x);
    let ix = hx & 0x7FFFFFFF;
    if ix <= 0x3FE921FB {
        y[0] = x;
        y[1] = 0.0;
        return 0;
    }
    if ix < 0x4002D97C {
        if hx > 0 {
            z = x - PIO2_1;
            if ix != 0x3FF921FB {
                y[0] = z - PIO2_1T;
                y[1] = (z - y[0]) - PIO2_1T;
            } else {
                z -= PIO2_2;
                y[0] = z - PIO2_2T;
                y[1] = (z - y[0]) - PIO2_2T;
            }
            return 1;
        } else {
            z = x + PIO2_1;
            if ix != 0x3FF921FB {
                y[0] = z + PIO2_1T;
                y[1] = (z - y[0]) + PIO2_1T;
            } else {
                z += PIO2_2;
                y[0] = z + PIO2_2T;
                y[1] = (z - y[0]) + PIO2_2T;
            }
            return -1;
        }
    }
    if ix <= 0x413921FB {
        let mut t = x.abs();
        let n = (t * INVPIO2 + HALF) as i32;
        let fv = n as f64;
        let mut r = t - fv * PIO2_1;
        let mut w = fv * PIO2_1T;
        if n < 32 && ix != NPIO2_HW[(n - 1) as usize] {
            y[0] = r - w;
        } else {
            let j = ix >> 20;
            y[0] = r - w;
            let high = high_word(y[0]);
            let mut i = j - ((high >> 20) & 0x7FF);
            if i > 16 {
                t = r;
                w = fv * PIO2_2;
                r = t - w;
                w = fv * PIO2_2T - ((t - r) - w);
                y[0] = r - w;
                let high = high_word(y[0]);
                i = j - ((high >> 20) & 0x7FF);
                if i > 49 {
                    t = r;
                    w = fv * PIO2_3;
                    r = t - w;
                    w = fv * PIO2_3T - ((t - r) - w);
                    y[0] = r - w;
                }
            }
        }
        y[1] = (r - y[0]) - w;
        if hx < 0 {
            y[0] = -y[0];
            y[1] = -y[1];
            return -n;
        }
        return n;
    }
    // all other (large) arguments
    if ix >= 0x7FF00000 {
        y[0] = x - x;
        y[1] = x - x;
        return 0;
    }
    // z = scalbn(|x|, ilogb(x) - 23), assembled by bit like the C macros
    // (SET_LOW_WORD into z=0, then SET_HIGH_WORD — one assembly, same bits)
    let low = low_word(x);
    let e0 = (ix >> 20) - 1046;
    let newhigh = (ix as u32).wrapping_sub((e0 as u32) << 20);
    z = f64::from_bits(((newhigh as u64) << 32) | (low as u64)); // SET_HIGH_WORD
    let mut tx = [0.0f64; 3];
    for t in &mut tx[..2] {
        *t = (z as i32) as f64;
        z = (z - *t) * TWO24;
    }
    tx[2] = z;
    let mut nx = 3i32;
    while tx[(nx - 1) as usize] == 0.0 {
        nx -= 1;
    }
    let n = kernel_rem_pio2(&tx, y, e0, nx, 2, &TWO_OVER_PI);
    if hx < 0 {
        y[0] = -y[0];
        y[1] = -y[1];
        return -n;
    }
    n
}

/// ieee754.cc __kernel_rem_pio2 — last three digits of n with
/// y = x - n*pi/2, |y| < pi/2; x is nx 24-bit chunks with scaled exponent e0.
fn kernel_rem_pio2(x: &[f64], y: &mut [f64; 2], e0: i32, nx: i32, prec: i32, ipio2: &[i32]) -> i32 {
    const INIT_JK: [i32; 4] = [2, 3, 4, 6];
    #[rustfmt::skip]
    const PIO2: [f64; 8] = [
        1.57079625129699707031e+00, 7.54978941586159635335e-08,
        5.39030252995776476554e-15, 3.28200341580791294123e-22,
        1.27065575308067607349e-29, 1.22933308981111328932e-36,
        2.73370053816464559624e-44, 2.16741683877804819444e-51,
    ];
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;
    const TWO24: f64 = 1.67772160000000000000e+07;
    const TWON24: f64 = 5.96046447753906250000e-08;

    let jk = INIT_JK[prec as usize];
    let jp = jk;
    let jx = nx - 1;
    let mut jv = (e0 - 3) / 24; // C integer division truncates toward zero
    if jv < 0 {
        jv = 0;
    }
    let mut q0 = e0 - 24 * (jv + 1);

    let mut f = [0.0f64; 20];
    let mut q = [0.0f64; 20];
    let mut fq = [0.0f64; 20];
    let mut iq = [0i32; 20];

    // f[0..=jx+jk] where f[jx+jk] = ipio2[jv+jk]
    let m = jx + jk;
    let mut j = jv - jx;
    for fi in f.iter_mut().take((m + 1) as usize) {
        *fi = if j < 0 {
            ZERO
        } else {
            ipio2[j as usize] as f64
        };
        j += 1;
    }

    // q[0..=jk]
    for (i, qi) in q.iter_mut().enumerate().take((jk + 1) as usize) {
        let mut fw = 0.0;
        for jj in 0..=jx {
            fw += x[jj as usize] * f[(jx + i as i32 - jj) as usize];
        }
        *qi = fw;
    }

    let mut jz = jk;
    let (n, ih, mut z) = 'recompute: loop {
        let mut n;
        // distill q[] into iq[] reversingly
        let mut zz = q[jz as usize];
        let mut i = 0i32;
        let mut j = jz;
        while j > 0 {
            let fw = (TWON24 * zz) as i32 as f64;
            iq[i as usize] = (zz - TWO24 * fw) as i32;
            zz = q[(j - 1) as usize] + fw;
            i += 1;
            j -= 1;
        }
        // compute n
        let mut z = scalbn(zz, q0);
        z -= 8.0 * (z * 0.125).floor();
        n = z as i32;
        z -= n as f64;
        let mut ih = 0i32;
        if q0 > 0 {
            let i = iq[(jz - 1) as usize] >> (24 - q0);
            n += i;
            iq[(jz - 1) as usize] -= i << (24 - q0);
            ih = iq[(jz - 1) as usize] >> (23 - q0);
        } else if q0 == 0 {
            ih = iq[(jz - 1) as usize] >> 23;
        } else if z >= 0.5 {
            ih = 2;
        }
        if ih > 0 {
            n += 1;
            let mut carry = 0;
            for ii in 0..jz {
                let iv = iq[ii as usize];
                if carry == 0 {
                    if iv != 0 {
                        carry = 1;
                        iq[ii as usize] = 0x1000000 - iv;
                    }
                } else {
                    iq[ii as usize] = 0xFFFFFF - iv;
                }
            }
            if q0 > 0 {
                match q0 {
                    1 => iq[(jz - 1) as usize] &= 0x7FFFFF,
                    2 => iq[(jz - 1) as usize] &= 0x3FFFFF,
                    _ => {}
                }
            }
            if ih == 2 {
                z = ONE - z;
                if carry != 0 {
                    z -= scalbn(ONE, q0);
                }
            }
        }
        // check if recomputation is needed
        if z == ZERO {
            let mut jor = 0;
            let mut i = jz - 1;
            while i >= jk {
                jor |= iq[i as usize];
                i -= 1;
            }
            if jor == 0 {
                let mut k = 1;
                while jk >= k && iq[(jk - k) as usize] == 0 {
                    k += 1;
                }
                let mut i = jz + 1;
                while i <= jz + k {
                    f[(jx + i) as usize] = ipio2[(jv + i) as usize] as f64;
                    let mut fw = 0.0;
                    for jj in 0..=jx {
                        fw += x[jj as usize] * f[(jx + i - jj) as usize];
                    }
                    q[i as usize] = fw;
                    i += 1;
                }
                jz += k;
                continue 'recompute;
            }
        }
        break (n, ih, z);
    };

    // chop off zero terms
    if z == 0.0 {
        jz -= 1;
        q0 -= 24;
        while iq[jz as usize] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        // break z into 24-bit if necessary
        z = scalbn(z, -q0);
        if z >= TWO24 {
            let fw = (TWON24 * z) as i32 as f64;
            iq[jz as usize] = (z - TWO24 * fw) as i32;
            jz += 1;
            q0 += 24;
            iq[jz as usize] = fw as i32;
        } else {
            iq[jz as usize] = z as i32;
        }
    }
    // convert integer bit chunks to floating-point values
    let mut fw = scalbn(ONE, q0);
    let mut i = jz;
    while i >= 0 {
        q[i as usize] = fw * iq[i as usize] as f64;
        fw *= TWON24;
        i -= 1;
    }
    // compute PIo2[0..=jp] * q[jz..0]
    let mut i = jz;
    while i >= 0 {
        let mut fw2 = 0.0;
        let mut k = 0;
        while k <= jp && k <= jz - i {
            fw2 += PIO2[k as usize] * q[(i + k) as usize];
            k += 1;
        }
        fq[(jz - i) as usize] = fw2;
        i -= 1;
    }
    // compress fq[] into y[] (prec is always 2 from rem_pio2; case 3 kept for
    // completeness, unreachable)
    match prec {
        0 => {
            let mut w = 0.0;
            let mut i = jz;
            while i >= 0 {
                w += fq[i as usize];
                i -= 1;
            }
            y[0] = if ih == 0 { w } else { -w };
        }
        1 | 2 => {
            let mut w = 0.0;
            let mut i = jz;
            while i >= 0 {
                w += fq[i as usize];
                i -= 1;
            }
            y[0] = if ih == 0 { w } else { -w };
            w = fq[0] - w;
            let mut i = 1;
            while i <= jz {
                w += fq[i as usize];
                i += 1;
            }
            y[1] = if ih == 0 { w } else { -w };
        }
        _ => {
            let mut i = jz;
            while i > 0 {
                let w = fq[(i - 1) as usize] + fq[i as usize];
                fq[i as usize] += fq[(i - 1) as usize] - w;
                fq[(i - 1) as usize] = w;
                i -= 1;
            }
            let mut i = jz;
            while i > 1 {
                let w = fq[(i - 1) as usize] + fq[i as usize];
                fq[i as usize] += fq[(i - 1) as usize] - w;
                fq[(i - 1) as usize] = w;
                i -= 1;
            }
            let mut w = 0.0;
            let mut i = jz;
            while i >= 2 {
                w += fq[i as usize];
                i -= 1;
            }
            // the C also sets y[2] = ±w; our callers (prec = 2) use y[0..2] only
            let _ = w;
            if ih == 0 {
                y[0] = fq[0];
                y[1] = fq[1];
            } else {
                y[0] = -fq[0];
                y[1] = -fq[1];
            }
        }
    }
    n & 7
}

/// ieee754.cc atan.
#[must_use]
pub fn atan(mut x: f64) -> f64 {
    #[rustfmt::skip]
    const ATANHI: [f64; 4] = [
        4.63647609000806093515e-01, 7.85398163397448278999e-01,
        9.82793723247329054082e-01, 1.57079632679489655800e+00,
    ];
    #[rustfmt::skip]
    const ATANLO: [f64; 4] = [
        2.26987774529616870924e-17, 3.06161699786838301793e-17,
        1.39033110312309984516e-17, 6.12323399573676603587e-17,
    ];
    #[rustfmt::skip]
    const AT: [f64; 11] = [
        3.33333333333329318027e-01, -1.99999999998764832476e-01,
        1.42857142725034663711e-01, -1.11111104054623557880e-01,
        9.09088713343650656196e-02, -7.69187620504482999495e-02,
        6.66107313738753120669e-02, -5.83357013379057348645e-02,
        4.97687799461593236017e-02, -3.65315727442169155270e-02,
        1.62858201153657823623e-02,
    ];
    const ONE: f64 = 1.0;
    const HUGE_: f64 = 1.0e300;

    let hx = high_word(x);
    let ix = hx & 0x7FFFFFFF;
    if ix >= 0x44100000 {
        let low = low_word(x);
        if ix > 0x7FF00000 || (ix == 0x7FF00000 && low != 0) {
            return x + x; // NaN
        }
        return if hx > 0 {
            ATANHI[3] + ATANLO[3]
        } else {
            -ATANHI[3] - ATANLO[3]
        };
    }
    let id: i32;
    if ix < 0x3FDC0000 {
        if ix < 0x3E400000 && HUGE_ + x > ONE {
            return x;
        }
        id = -1;
    } else {
        x = x.abs();
        if ix < 0x3FF30000 {
            if ix < 0x3FE60000 {
                id = 0;
                x = (2.0 * x - ONE) / (2.0 + x);
            } else {
                id = 1;
                x = (x - ONE) / (x + ONE);
            }
        } else if ix < 0x40038000 {
            id = 2;
            x = (x - 1.5) / (ONE + 1.5 * x);
        } else {
            id = 3;
            x = -1.0 / x;
        }
    }
    let z = x * x;
    let w = z * z;
    let s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
    let s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
    if id < 0 {
        return x - x * (s1 + s2);
    }
    let z = ATANHI[id as usize] - ((x * (s1 + s2) - ATANLO[id as usize]) - x);
    if hx < 0 { -z } else { z }
}

/// V8 Math.atan2 — ieee754.cc atan2, line for line.
#[must_use]
pub fn atan2(y: f64, x: f64) -> f64 {
    const TINY: f64 = 1.0e-300;
    const ZERO: f64 = 0.0;
    const PI_O_4: f64 = 7.8539816339744827900E-01;
    const PI_O_2: f64 = 1.5707963267948965580E+00;
    const PI: f64 = 3.1415926535897931160E+00;
    const PI_LO: f64 = 1.2246467991473531772E-16;

    let (hx, lx) = (high_word(x), low_word(x));
    let (hy, ly) = (high_word(y), low_word(y));
    let ix = hx & 0x7FFFFFFF;
    let iy = hy & 0x7FFFFFFF;
    // x or y is NaN — C: (ix | ((lx | NegateWithWraparound<int32_t>(lx)) >> 31)) > 0x7FF00000,
    // all in uint32 (the >>31 is a LOGICAL shift giving 0 or 1)
    let ng_lx = (lx as i32).wrapping_neg() as u32;
    let ng_ly = (ly as i32).wrapping_neg() as u32;
    if (ix as u32) | ((lx | ng_lx) >> 31) > 0x7FF00000
        || (iy as u32) | ((ly | ng_ly) >> 31) > 0x7FF00000
    {
        return x + y;
    }
    if ((hx.wrapping_sub(0x3FF00000) as u32) | lx) == 0 {
        return atan(y); // x = 1.0
    }
    let mut m = ((hy >> 31) & 1) | ((hx >> 30) & 2); // 2*sign(x) + sign(y)

    // y = 0
    if (iy as u32 | ly) == 0 {
        match m {
            0 | 1 => return y,      // atan(+-0, +anything) = +-0
            2 => return PI + TINY,  // atan(+0, -anything) = pi
            _ => return -PI - TINY, // atan(-0, -anything) = -pi
        }
    }
    // x = 0
    if (ix as u32 | lx) == 0 {
        return if hy < 0 {
            -PI_O_2 - TINY
        } else {
            PI_O_2 + TINY
        };
    }
    // x is INF
    if ix == 0x7FF00000 {
        if iy == 0x7FF00000 {
            match m {
                0 => return PI_O_4 + TINY,
                1 => return -PI_O_4 - TINY,
                2 => return 3.0 * PI_O_4 + TINY,
                _ => return -3.0 * PI_O_4 - TINY,
            }
        } else {
            match m {
                0 => return ZERO,
                1 => return -ZERO,
                2 => return PI + TINY,
                _ => return -PI - TINY,
            }
        }
    }
    // y is INF
    if iy == 0x7FF00000 {
        return if hy < 0 {
            -PI_O_2 - TINY
        } else {
            PI_O_2 + TINY
        };
    }

    // compute y/x
    let k = (iy - ix) >> 20;
    let z;
    if k > 60 {
        z = PI_O_2 + 0.5 * PI_LO;
        m &= 1;
    } else if hx < 0 && k < -60 {
        z = 0.0; // 0 > |y|/x > -2**-60
    } else {
        z = atan((y / x).abs()); // safe to do y/x
    }
    match m {
        0 => z,
        1 => -z,
        2 => PI - (z - PI_LO), // atan(+, -)
        _ => (z - PI_LO) - PI, // atan(-, -)
    }
}

/// V8 Math.cos — ieee754.cc cos.
#[must_use]
pub fn cos(x: f64) -> f64 {
    let mut y = [0.0f64; 2];
    let z = 0.0f64;
    let ix = high_word(x) & 0x7FFFFFFF;
    if ix <= 0x3FE921FB {
        kernel_cos(x, z)
    } else if ix >= 0x7FF00000 {
        x - x // cos(Inf or NaN) is NaN
    } else {
        let n = rem_pio2(x, &mut y);
        match n & 3 {
            0 => kernel_cos(y[0], y[1]),
            1 => -kernel_sin(y[0], y[1], 1),
            2 => -kernel_cos(y[0], y[1]),
            _ => kernel_sin(y[0], y[1], 1),
        }
    }
}

/// V8 Math.sin — ieee754.cc sin.
#[must_use]
pub fn sin(x: f64) -> f64 {
    let mut y = [0.0f64; 2];
    let z = 0.0f64;
    let ix = high_word(x) & 0x7FFFFFFF;
    if ix <= 0x3FE921FB {
        kernel_sin(x, z, 0)
    } else if ix >= 0x7FF00000 {
        x - x // sin(Inf or NaN) is NaN
    } else {
        let n = rem_pio2(x, &mut y);
        match n & 3 {
            0 => kernel_sin(y[0], y[1], 1),
            1 => kernel_cos(y[0], y[1]),
            2 => -kernel_sin(y[0], y[1], 1),
            _ => -kernel_cos(y[0], y[1]),
        }
    }
}
