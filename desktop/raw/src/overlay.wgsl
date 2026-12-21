@group(0) @binding(0) var atlas: texture_2d<f32>;

struct Varying {
    @builtin(position) position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) ink: vec4<f32>,
    @location(3) glyph: vec3<f32>,
}

@vertex fn vertex(@builtin(vertex_index) index: u32,
   @location(0) rect: vec4<f32>, @location(1) transform: vec4<f32>,
   @location(2) ink: vec4<f32>, @location(3) glyph: vec4<f32>) -> Varying {
    let corners = array<vec2<f32>,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(1,1),
        vec2f(-1,-1),vec2f(1,1),vec2f(-1,1));
    let local = corners[index] * (rect.zw + select(vec2f(1),vec2f(0),glyph.z<0.));
    let rotated = mat2x2f(transform.xy,vec2f(-transform.y,transform.x))*local;
    let ndc = (rect.xy+rotated) * transform.zw + vec2f(-1,1);
    return Varying(vec4f(ndc,0,1),local,rect.zw,ink,glyph.xyz);
}

@fragment fn fragment(input: Varying) -> @location(0) vec4<f32> {
    let radius = input.glyph.z;
    var alpha: f32;
    if radius < 0. {
        let texel = input.glyph.xy + input.local + input.half_size;
        alpha = textureLoad(atlas,vec2i(texel),0).r;
    } else {
        let q = abs(input.local) - input.half_size + radius;
        let distance = min(max(q.x,q.y),0.) + length(max(q,vec2f(0))) - radius;
        alpha = clamp(0.5-distance,0.,1.);
    }
    return vec4f(input.ink.rgb,input.ink.a*alpha);
}
