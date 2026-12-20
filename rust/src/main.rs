//! Three kernels, written to compile the same way in Rattle (see ../rattle/src/main.rt).
use std::hint::black_box;
use std::time::Instant;

const SIEVE_LIMIT: usize = 50_000_000;
const MATMUL_N: usize = 384;
const MANDEL_SIZE: usize = 1024;
const MANDEL_MAX_ITER: u32 = 200;
const REPEATS: usize = 3;

fn sieve(limit: usize) -> usize {
    if limit < 2 {
        return 0;
    }
    let mut is_prime = vec![1u8; limit + 1];
    is_prime[0] = 0;
    is_prime[1] = 0;
    let mut p = 2;
    while p * p <= limit {
        if is_prime[p] == 1 {
            let mut m = p * p;
            while m <= limit {
                is_prime[m] = 0;
                m += p;
            }
        }
        p += 1;
    }
    let mut count = 0;
    let mut i = 0;
    while i <= limit {
        if is_prime[i] == 1 {
            count += 1;
        }
        i += 1;
    }
    count
}

fn matmul(n: usize) -> f64 {
    let mut a = vec![0.0f64; n * n];
    let mut b = vec![0.0f64; n * n];
    let mut c = vec![0.0f64; n * n];
    let mut i = 0;
    while i < n {
        let mut j = 0;
        while j < n {
            a[i * n + j] = ((i + j) % 17) as f64 * 0.5;
            b[i * n + j] = ((i * 3 + j) % 13) as f64 * 0.25;
            j += 1;
        }
        i += 1;
    }
    for i in 0..n {
        for k in 0..n {
            let aik = a[i * n + k];
            for j in 0..n {
                c[i * n + j] += aik * b[k * n + j];
            }
        }
    }
    let mut sum = 0.0;
    for v in c {
        sum += v;
    }
    sum
}

fn mandelbrot(size: usize, max_iter: u32) -> usize {
    let mut inside = 0;
    for py in 0..size {
        let ci = (py as f64 / size as f64) * 2.4 - 1.2;
        for px in 0..size {
            let cr = (px as f64 / size as f64) * 3.2 - 2.2;
            let mut zr = 0.0;
            let mut zi = 0.0;
            let mut iter = 0;
            while iter < max_iter {
                let zr2 = zr * zr;
                let zi2 = zi * zi;
                if zr2 + zi2 > 4.0 {
                    break;
                }
                zi = 2.0 * zr * zi + ci;
                zr = zr2 - zi2 + cr;
                iter += 1;
            }
            if iter == max_iter {
                inside += 1;
            }
        }
    }
    inside
}

fn main() {
    let mut best_sieve = f64::MAX;
    let mut best_matmul = f64::MAX;
    let mut best_mandel = f64::MAX;
    let mut check_sieve = 0usize;
    let mut check_matmul = 0.0f64;
    let mut check_mandel = 0usize;
    for _ in 0..REPEATS {
        let start = Instant::now();
        check_sieve = sieve(SIEVE_LIMIT);
        best_sieve = best_sieve.min(start.elapsed().as_secs_f64() * 1000.0);
        let start = Instant::now();
        check_matmul = matmul(MATMUL_N);
        best_matmul = best_matmul.min(start.elapsed().as_secs_f64() * 1000.0);
        let start = Instant::now();
        check_mandel = mandelbrot(MANDEL_SIZE, MANDEL_MAX_ITER);
        best_mandel = best_mandel.min(start.elapsed().as_secs_f64() * 1000.0);
    }
    black_box((check_sieve, check_matmul, check_mandel));
    println!("sieve_ms {best_sieve:.1}");
    println!("matmul_ms {best_matmul:.1}");
    println!("mandelbrot_ms {best_mandel:.1}");
    println!("sieve_primes {check_sieve}");
    println!("matmul_sum {check_matmul:.3}");
    println!("mandelbrot_inside {check_mandel}");
}
