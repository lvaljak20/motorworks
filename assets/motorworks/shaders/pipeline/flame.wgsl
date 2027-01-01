// The fire of a jet, from src/tracer.rs: u from 0 to 1 is the tongue, which leaves the pipe at v = 0, and u from 2
// to 3 the glow in the pipe. The colour's red is how far the throttle is open, its green how far on the flicker is.
fn said(linear: f32) -> f32 {
    // The game hands over colours as linear light.
    return select(1.055 * pow(linear, 1.0 / 2.4) - 0.055, linear * 12.92, linear <= 0.0031308);
}

fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let open = said(input.color.r);
    let turn = said(input.color.g) * 6.2831853;
    let hot = vec3(1.0, 0.93, 0.74);
    let warm = vec3(1.0, 0.64, 0.24);
    let red = vec3(0.90, 0.30, 0.10);
    if (input.uv.x >= 1.5) {
        let at = vec2(input.uv.x - 2.5, input.uv.y - 0.5) * 2.0;
        let near = max(1.0 - length(at), 0.0);
        let beat = 0.92 + 0.08 * sin(turn * 3.0);
        let much = near * near * (0.35 + 0.65 * open) * beat;
        return vec4(pow(mix(red, hot, smoothstep(0.15, 0.85, near)), vec3(2.2)), much * 0.95);
    }
    let v = clamp(input.uv.y, 0.0, 1.0);
    // It wavers, more so towards its end.
    let waver = (sin(v * 9.0 - turn * 2.0) * 0.10 + sin(v * 17.0 - turn * 3.0) * 0.05) * v;
    let u = (input.uv.x * 2.0 - 1.0) - waver;
    let side = abs(u) / mix(0.80, 0.34, sqrt(v));
    let body = pow(max(1.0 - side * side, 0.0), 1.6);
    let fades = pow(1.0 - v, 1.9);
    let licks = 0.80 + 0.20 * sin(v * 24.0 - turn * 4.0 + u * 6.0);
    let core = exp(-side * side * 7.0) * pow(max(1.0 - v / 0.55, 0.0), 1.3);
    // Bright knots, one behind the other, when it is wide open.
    let knots = core * pow(0.5 + 0.5 * cos(v * 44.0), 3.0) * open;
    let much = (body * fades * licks * 0.66 + core * 0.36 + knots * 0.30) * (0.30 + 0.70 * open);
    let tone = mix(mix(red, warm, clamp(body * fades * 1.5, 0.0, 1.0)), hot, clamp(core * 0.75 + knots, 0.0, 1.0));
    return vec4(pow(tone, vec3(2.2)), clamp(much, 0.0, 0.9));
}
