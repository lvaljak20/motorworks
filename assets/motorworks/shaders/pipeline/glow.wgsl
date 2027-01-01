// The light of src/tracer.rs: u from 0 to 1 is a round flash, u from 2 to 3 a streak whose head is at v = 1.
fn pipeline_fragment(input: PipelineInput) -> vec4<f32> {
    let streak = input.uv.x >= 1.5;
    let u = select(input.uv.x, input.uv.x - 2.0, streak) * 2.0 - 1.0;
    let v = clamp(input.uv.y, 0.0, 1.0);
    var halo = 0.0;
    var core = 0.0;
    if (streak) {
        let side = max(1.0 - abs(u), 0.0);
        let along = v * v;
        halo = side * side * along;
        core = smoothstep(0.55, 0.85, side) * smoothstep(0.15, 1.0, v);
    } else {
        let near = max(1.0 - length(vec2(u, v * 2.0 - 1.0)), 0.0);
        halo = near * near;
        core = smoothstep(0.72, 0.96, near);
    }
    let light = input.color.rgb * halo * 0.9 + mix(input.color.rgb, vec3(1.0), 0.7) * core;
    return vec4(light, input.color.a);
}
