//! Gradient Descent Library
//! This library provides a simple implementation of the gradient descent algorithm
//! for minimizing univariate functions.
//! # Examples
//! ```rust
//! use gradient_descent::gradient_descent;
//!     let start_x = 0.0; // Starting point
//!     let learning_rate = 0.1; // Learning rate
//!     let max_iterations = 1000;
//!     let tolerance = 1e-6;
//!    // Define a parabolic function with a minimum at (10,10)
//!     const Y: f64 = 10.0;
//!     const X: f64 = 10.0;
//!     let f = |x: f64| -> f64 { (x - X) * (x - X) + Y };
//!     let (min_x, steps) = gradient_descent(start_x, learning_rate, max_iterations, tolerance, f);
//!     println!(
//!         "Minimum found at x = {:.6}, f(x) = {:.6} after {} iterations",
//!         min_x,
//!         f(min_x),
//!         steps
//!     );
//! ```

#[cfg(feature = "tracing")]
use std::io::Write;

// Numerical differentiation using the central difference method
// This approximates the gradient (derivative) for F.
fn central_difference<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// Gradient Descent algorithm implementation
pub fn gradient_descent<F, W>(
    mut x: f64,
    learning_rate: f64,
    max_iterations: usize,
    tolerance: f64,
    f: F,
    #[cfg(feature = "tracing")] mut debug_writer: std::io::BufWriter<W>,
) -> (f64, usize)
where
    F: Fn(f64) -> f64,
    W: std::io::Write,
{
    let mut iterations = 0;
    let mut prev_value = f(x);

    for _ in 0..max_iterations {
        let grad = central_difference(&f, x, 1e-6); // Use small h for accuracy
        x -= learning_rate * grad;

        let current_value = f(x);
        iterations += 1;

        #[cfg(feature = "tracing")]
        writeln!(
            debug_writer,
            "{} {:.6} {:.6}",
            iterations,
            x.to_degrees(),
            current_value
        )
        .expect("Failed to write debug info");
        // Check for convergence
        if (prev_value - current_value).abs() < tolerance {
            break;
        }

        prev_value = current_value;
    }

    (x, iterations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gradient_descent() {
        // Define a simple quadratic function with a minimum at x = 2.0
        let f = |x: f64| (x - 2.0) * (x - 2.0);
        let (min_x, steps) = gradient_descent(0.0, 0.1, 1000, 1e-6, f);

        println!(
            "Minimum found at x = {:.6}, f(x) = {:.6} after {} iterations",
            min_x,
            f(min_x),
            steps
        );

        println!("Error: {}", (f(min_x) - 2.0).abs());
        assert!(f(min_x).abs() < 1e-4);
        assert!(steps < 1000);
    }
}
