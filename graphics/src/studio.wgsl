struct Studio {
    camera: mat4x4f,
    eye_light: vec4f,
    options: vec4f,
    frame: vec4f,
}
@group(0) @binding(0) var<uniform> studio: Studio;
struct Fragment {
    @builtin(position) clip: vec4f,
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec3f,
    @location(3) kind: f32,
}
@vertex fn vertex(@location(0) p: vec3f, @location(1) n: vec3f,
                  @location(2) color: vec3f, @location(3) kind: f32) -> Fragment {
    var out: Fragment;
    out.clip = select(studio.camera * vec4f(p,1.), vec4f(p,1.), kind < -0.5);
    out.position = p;
    out.normal = n;
    out.color = color;
    out.kind = kind;
    return out;
}
fn output_color(linear: vec3f) -> vec4f {
    let safe = max(linear, vec3f(0.));
    return vec4f(select(pow(safe,vec3f(1./2.2)),safe,studio.options.y > 0.5),1.);
}
fn grain(p: vec3f) -> f32 {
    let a=fract(p*vec3f(0.1031,0.11369,0.13787));
    let b=a+dot(a,a.yxz+19.19);
    return fract((b.x+b.y)*b.z)-0.5;
}
@fragment fn fragment(input: Fragment) -> @location(0) vec4f {
    if input.kind < -0.5 {
        let uv = (input.clip.xy-studio.frame.xy)/studio.frame.zw;
        let pos=(uv-vec2f(0.47,0.40))*vec2f(studio.options.w,1.);
        let light=exp(-2.7*dot(pos,pos));
        let bg=mix(vec3f(0.082,0.090,0.098),vec3f(0.345,0.326,0.30),light);
        return output_color(bg+grain(vec3f(input.clip.xy,1.))*0.005);
    }
    let clay=studio.options.x>0.5;
    let surface=select(input.kind,1.,clay);
    let v=normalize(studio.eye_light.xyz-input.position);
    var n=normalize(input.normal);
    let speckle=grain(floor(input.position*2750.));
    let skin=surface<0.5;
    let eye=abs(surface-3.)<0.1;
    var color=pow(select(input.color,vec3f(0.77,0.73,0.68),clay),vec3f(2.2));
    var key=normalize(vec3f(-0.70,0.82,0.86));
    var ambient=vec3f(0.24,0.26,0.30);
    if studio.eye_light.w>0.5 {
        key=normalize(vec3f(0.92,0.28,0.23));
        ambient=vec3f(0.15,0.15,0.18);
    }
    if studio.eye_light.w>1.5 {
        key=normalize(vec3f(-0.25,0.45,1.));
        ambient=vec3f(0.38,0.41,0.46);
    }
    let hemi=n.y*0.23+1.;
    let ndl=dot(n,key);
    let wrap=select(0.12,0.25,skin);
    let lambert=max(0.,(ndl+wrap)/(1.+wrap));
    let fill=max(0.,dot(n,normalize(vec3f(0.86,0.1,0.52))));
    let rim=max(0.,dot(n,normalize(vec3f(0.7,0.52,-0.66))));
    let h=normalize(key+v);
    let gloss=select(0.,studio.options.z,skin);
    let power=select(66.-gloss*46.,380.,eye);
    let shine=select(select(0.018,0.073-gloss*0.049,skin),0.75,eye);
    let glint=pow(max(dot(n,h),0.),power)*shine;
    let edge=pow(1.-clamp(dot(n,v),0.,1.),3.);
    let diffuse=ambient*hemi+vec3f(1.04,0.985,0.926)*lambert+vec3f(0.14,0.17,0.21)*fill;
    var result=color*diffuse+glint+(color*0.70+vec3f(0.11,0.12,0.15)*edge)*rim*rim;
    if skin {
        // A broader warm diffuse component at the terminator and cool
        // grazing highlights keep the cheeks rounded in sidelight.
        let scatter=exp(-7.5*ndl*ndl);
        result+=color*scatter*vec3f(0.095,0.028,0.01);
        result+=vec3f(0.052,0.061,0.071)*edge*max(0.,ndl);
        result+=glint*0.36*speckle;
    }
    result*=1.+speckle*select(0.037,0.092,skin);
    return output_color(result);
}
