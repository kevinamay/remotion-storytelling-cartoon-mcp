/// Deterministic animation helpers matching Remotion's `interpolate` and `spring` physics.

/// Linear interpolation across piecewise control points with clamping at both ends.
pub fn interpolate(val: f64, input: &[f64], output: &[f64]) -> f64 {
    assert_eq!(input.len(), output.len());
    assert!(input.len() >= 2);
    if val <= input[0] {
        return output[0];
    }
    let last = input.len() - 1;
    if val >= input[last] {
        return output[last];
    }
    for i in 0..last {
        if val >= input[i] && val <= input[i + 1] {
            let span = input[i + 1] - input[i];
            if span.abs() < 1e-12 {
                return output[i + 1];
            }
            let t = (val - input[i]) / span;
            return output[i] + t * (output[i + 1] - output[i]);
        }
    }
    output[last]
}

/// Analytical / sub-stepped damped harmonic spring (Remotion-compatible parameters).
pub fn spring(frame: f64, fps: f64, damping: f64, stiffness: f64, mass: f64) -> f64 {
    if frame <= 0.0 {
        return 0.0;
    }
    let dt = 1.0 / (fps * 8.0);
    let steps = (frame * 8.0).round() as usize;
    let mut pos = 0.0_f64;
    let mut vel = 0.0_f64;
    for _ in 0..steps {
        let force = -stiffness * (pos - 1.0) - damping * vel;
        let acc = force / mass;
        vel += acc * dt;
        pos += vel * dt;
    }
    pos
}

/// Escape text safely for SVG `<text>` elements.
pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
