struct Studio {
    camera: mat4x4f,
    eye_light: vec4f,
    options: vec4f,
    frame: vec4f,
    sun: mat4x4f,
    key: vec4f,
    anatomy: vec4f,
}
@group(0) @binding(0) var<uniform> studio: Studio;
@group(1) @binding(0) var light_depth: texture_depth_2d;
@group(1) @binding(1) var compare_depth: sampler_comparison;

@vertex fn caster(@location(0) p: vec3f) -> @builtin(position) vec4f {
    return studio.sun * vec4f(p,1.);
}

// Filter a disk in light space. Normal bias in world units tracks the
// projected texel footprint for both portrait and whole-figure views.
fn visibility(p: vec3f, n: vec3f) -> f32 {
    let q = studio.sun * vec4f(p + n * (studio.key.w * 1.9),1.);
    let uv = q.xy * vec2f(0.5,-0.5) + 0.5;
    let edge = max(abs(q.x), abs(q.y));
    let depth = q.z - 0.18 * studio.key.w;
    var lit = 0.;
    var offset = vec2f(1.,0.);
    let step = 1. / f32(textureDimensions(light_depth).x);
    for (var i=0; i<12; i++) {
        let delta = step * 1.55 * sqrt(f32(i) + 0.45) * offset;
        lit += textureSampleCompareLevel(light_depth,compare_depth,uv+delta,depth);
        offset = vec2f(-0.7374*offset.x - 0.6755*offset.y, 0.6755*offset.x - 0.7374*offset.y);
    }
    return mix(lit / 12.,1.,smoothstep(0.90,1.,edge));
}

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
// Smooth, object-space pigment fields. Interpolating a 3D lattice avoids
// seams on profiles and makes the detail stay on the skin during orbit.
fn noise(p: vec3f) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (3. - 2.*f);
    let x = vec3f(1.,0.,0.);
    let y = x.zxy;
    let z = x.yzx;
    let lo = mix(vec4f(grain(cell),grain(cell+y),grain(cell+z),grain(cell+y+z)),
                 vec4f(grain(cell+x),grain(cell+x+y),grain(cell+x+z),grain(cell+x+y+z)),u.x);
    let yz = mix(lo.xz,lo.yw,u.y);
    return mix(yz.x,yz.y,u.z);
}
// One irregular pigment focus per occupied cell. The rim of a
// spot never reaches its cell boundary. Two rotated grids and a
// slowly varying field break up otherwise regular distributions.
fn speck(coordinates: vec2f, radius: f32, coverage: f32) -> f32 {
    let id = floor(coordinates);
    let seeds = vec3f(grain(vec3f(id,1.)), grain(vec3f(id,3.)), grain(vec3f(id,9.)));
    let delta = (fract(coordinates)-0.5-seeds.xy*0.53) * vec2f(0.89+0.39*seeds.x,1.08);
    let lim = radius*(0.72 + seeds.z*0.56);
    let opacity = smoothstep(0.39-coverage,0.55-coverage,seeds.z);
    return opacity * (1.-smoothstep(0.003,lim*lim,dot(delta,delta)));
}
fn region(delta: vec2f, extent: vec2f) -> f32 {
    let r=delta/extent;
    return exp(-dot(r,r));
}

@fragment fn fragment(input: Fragment) -> @location(0) vec4f {
    let p = input.position;
    let footprint = length(fwidth(p));
    if input.kind < -0.5 {
        let uv = (input.clip.xy-studio.frame.xy)/studio.frame.zw;
        let pos=(uv-vec2f(0.47,0.40))*vec2f(studio.options.w,1.);
        let light=exp(-2.7*dot(pos,pos));
        let bg=mix(vec3f(0.082,0.090,0.098),vec3f(0.345,0.326,0.30),light);
        return output_color(bg+grain(vec3f(input.clip.xy,1.))*0.005);
    }
    let clay=studio.options.x>0.5;
    let surface=select(input.kind,1.,clay);
    let v=normalize(studio.eye_light.xyz-p);
    let skin=surface<0.5;
    let hair=abs(surface-2.)<0.1;
    let eye=abs(surface-3.)<0.1;
    let lip=abs(surface-4.)<0.1;
    var n=normalize(input.normal);
    if (hair && dot(n,v)<0.) { n=-n; }
    let key=studio.key.xyz;
    let vis=visibility(p,n);
    var color=pow(select(input.color,vec3f(0.77,0.73,0.68),clay),vec3f(2.2));
    let detail=1.-smoothstep(0.00042,0.0019,footprint);
    let fine=grain(floor(p*3100.))*detail;
    let mm=p*studio.anatomy.x;
    let face=vec2f(abs(mm.x)*studio.anatomy.y,mm.y-1510.);
    let front=smoothstep(22.,59.,mm.z);
    var sheen=1.;
    var oil=0.;
    if skin || lip {
        let field=noise(mm*0.093);
        let flush=noise(mm*0.344 + field*0.54);
        let pores=noise(mm*1.67)*detail;
        let mature=clamp(studio.anatomy.z,0.,1.);
        let cheek=region(face-vec2f(32.,86.),vec2f(26.,16.));
        let nose=region(face-vec2f(0.,81.),vec2f(14.,21.));
        let temple=region(face-vec2f(51.,117.),vec2f(15.,34.));
        let freckles=front*(cheek+0.58*nose+temple*0.67+mature*0.36);
        let sheet=mm.xy+mm.z*vec2f(0.037,0.23)+vec2f(field,flush)*0.21;
        let mottling=speck(sheet*0.31,0.189,0.21+field*0.34-0.1*studio.anatomy.w);
        let flecks=speck(vec2f(sheet.y+sheet.x*0.62,sheet.x-sheet.y*0.62)*0.55,0.175,0.32);
        let melanin=select((mottling*0.41+flecks*0.32)
                    *clamp(freckles+field*0.22,0.,1.)*detail,0.,lip);
        color*=1.+vec3f(0.052,-0.161,-0.124)*(field+flush*0.85)
                 +0.11*pores-vec3f(0.64,0.96,1.08)*melanin;
        let brow=region(face-vec2f(0.,142.),vec2f(35.,23.));
        oil=clamp(front*(nose*1.3+cheek*0.34+brow*0.61),0.,1.);
        sheen=clamp(0.84+0.91*pores+0.85*fine-0.58*melanin+0.38*field,0.1,2.);
        n=normalize(n+vec3f(fine,pores,flush*0.35)*0.103);
    }
    let side=studio.eye_light.w>0.5;
    let soft=studio.eye_light.w>1.5;
    let ambient=select(select(vec3f(0.159,0.162,0.192),vec3f(0.10,0.105,0.136),side),
                        vec3f(0.345,0.36,0.394),soft);
    let ndl=dot(n,key);
    let wrap=select(vec3f(0.10),vec3f(0.41,0.24,0.18),skin || lip);
    let direct=max(vec3f(0.),(ndl+wrap)/(1.+wrap));
    let fill=max(0.,dot(n,normalize(vec3f(0.77,0.06,0.62))));
    let rim=max(0.,dot(n,normalize(vec3f(0.85,0.44,-0.55))));
    let h=normalize(key+v);
    let ndh=clamp(dot(n,h),0.,1.);
    let edge=pow(1.-clamp(dot(n,v),0.,1.),3.);
    let bounce=vec3f(0.087,0.05,0.028)*max(0.,-n.y);
    let skylight=ambient*(1.+n.y*0.32)+vec3f(0.099,0.124,0.157)*fill+bounce;
    let shadow=mix(select(vec3f(0.065),vec3f(0.21,0.125,0.084),skin),vec3f(1.),vis);
    let diffuse=skylight+vec3f(1.22,1.165,1.116)*direct*shadow;
    var result=color*diffuse+(color*0.81+vec3f(0.16,0.19,0.24)*edge)*rim*rim;
    if skin || lip {
        let rough=studio.options.z;
        let coat=pow(ndh,select(144.-rough*102.,210.,lip))*(0.079-0.052*rough);
        let broad=pow(ndh,25.-rough*13.)*0.042;
        let fresnel=vec3f(0.11,0.125,0.157)*edge*max(0.,ndl);
        result+=((coat+broad)*sheen+fresnel)*vis;
        result+=color*vec3f(0.074,0.022,0.013)*exp(-6.*ndl*ndl);
    } else if eye {
        result+=vis*(pow(ndh,910.)*1.25+pow(ndh,72.)*0.068);
        result+=vec3f(0.065,0.081,0.10)*edge;
    } else if hair {
        let band=pow(max(0.,1.-abs(dot(n,h)-0.87)),12.);
        result+=(0.045*pow(ndh,21.)+0.009*band)*(0.6+fine*0.6)*vis;
    } else {
        result+=pow(ndh,54.)*0.014*vis;
    }
    result*=1.+fine*select(0.084,0.,clay);
    return output_color(result);
}
