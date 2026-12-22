struct Studio {
    camera: mat4x4f,
    eye_light: vec4f,
    options: vec4f,
    frame: vec4f,
    sun: mat4x4f,
    key: vec4f,
    anatomy: vec4f,
    features: vec4f,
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
    // Separate close contact (lashes, stitching) from the softer shadow
    // cast from a distance (jaw, hair, bent sleeves). The second set of
    // comparisons looks past the immediate surface, about 12 mm away.
    var far=0.;
    var contact=0.;
    let radius=step*0.0041/studio.key.w;
    for (var i=0; i<12; i++) {
        let ring=sqrt(f32(i)+0.45)*offset;
        let delta=step*1.3*ring;
        lit+=textureSampleCompareLevel(light_depth,compare_depth,uv+delta,depth);
        far+=textureSampleCompareLevel(light_depth,compare_depth,uv+radius*ring,depth-0.002);
        contact+=textureSampleCompareLevel(light_depth,compare_depth,uv+delta,depth-0.002);
        offset=vec2f(-0.7374*offset.x-0.6755*offset.y,0.6755*offset.x-0.7374*offset.y);
    }
    let shadow=clamp((lit+0.82*(far-contact))/12.,0.,1.);
    return mix(shadow,1.,smoothstep(0.90,1.,edge));
}

struct Fragment {
    @builtin(position) clip: vec4f,
    @location(0) position: vec3f,
    @location(1) normal: vec3f,
    @location(2) color: vec3f,
    @location(3) kind: f32,
    @location(4) guide: vec4f,
}
@vertex fn vertex(@location(0) p: vec3f, @location(1) n: vec3f,
                  @location(2) color: vec3f, @location(3) kind: f32, @location(4) guide: vec4f) -> Fragment {
    var out: Fragment;
    out.clip = select(studio.camera * vec4f(p,1.), vec4f(p,1.), kind < -0.5);
    out.position = p;
    out.normal = n;
    out.color = color;
    out.kind = kind;
    out.guide = guide;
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

// Return the depth and cross-slope of a fine fold in the skin.
// Three non-parallel ridges can share the same exposure and age mask.
fn furrows(offset: vec3f, gain: vec3f, scale: f32) -> vec2f {
    let d=offset*scale;
    let cut=exp(-d*d)*gain;
    return vec2f(dot(cut,vec3f(1.)),dot(cut,d));
}

fn expression_lines(face: vec2f, x: f32, age: f32, field: f32, flush: f32) -> vec2f {
    let y=face.y;
    let a=face.x;
    let jitter=field*0.62+flush*0.39;
    var lines=vec2f(0.);
    if y>130. && y<172. {
        let arch=y-0.0024*a*a+0.34*sin(x*0.26)+jitter+0.22*sin(0.51*x+0.19*y);
        let reach=region(vec2f(a,0.),vec2f(35.,1.));
        let offsets=vec3f(arch-141.+0.39*sin(x*0.10),arch-148.+cos(x*0.12),arch-155.+0.82*sin(0.18*x));
        lines+=furrows(offsets,vec3f(1.,0.81,0.68),2.96)*reach*age;
    }
    if y>86. && y<121. {
        let u=a-studio.features.x;
        let v=y-110.8-sign(x)*studio.features.z*0.45+jitter;
        let q=u-14.;
        let fan=region(vec2f(q-6.,0.),vec2f(6.,1.))*smoothstep(0.,4.,q);
        lines+=furrows(vec3f(v-0.22*q,v+1.1+0.42*q,v+1.27+0.87*q),
                        vec3f(1.,0.94,0.68),3.1)*fan*age;
        let arc=v+8.1-0.020*u*u;
        let pad=region(vec2f(u-1.8,0.),vec2f(11.,1.));
        lines+=furrows(vec3f(arc-0.09*u,arc+1.66+0.08*u,arc+3.7+0.009*u*u),
                       vec3f(0.61,0.39,0.74),3.6)*pad*(age+0.27);
    }
    return lines * clamp(0.78+1.83*flush+0.68*field,0.2,1.36);
}

// Depth plus the two partial derivatives of an irregular depression.
// Both fields fade before the boundary of the jittered cell. Rotate the
// second field to avoid a repeating grid on the cheek.
fn follicle(q: vec2f) -> vec3f {
    let cell=floor(q);
    let shift=vec2f(grain(vec3f(cell,7.)),grain(vec3f(cell,14.)));
    let seed=grain(vec3f(cell,3.));
    let d=(fract(q)-0.5-0.51*shift)*vec2f(1.08,0.91)/(0.124+0.071*seed);
    let z=dot(d,d);
    let h=(0.66+seed)*exp(-z)*(1.-smoothstep(2.,3.8,z));
    return vec3f(h,d*h);
}

// Knit loops on a jersey bend around alternating courses of yarn.
// A fine diagonal twill replaces them on the jacket and trousers.
fn weave(uv: vec2f, knit: bool) -> f32 {
    let x=uv.x*4.12;
    let y=uv.y*5.5;
    let wale=cos(x);
    let stitch=sin(y+1.81*abs(sin(0.5*x)));
    let twill=sin(1.3*x+0.69*y)+0.6*sin(y*1.2-x);
    return select(0.53*twill,0.54*wale+0.55*stitch,knit);
}

// Interpolated random bands run along the lock from root to tip.
// The patch coordinate carries a different phase for every lock.
fn line(x: f32) -> f32 {
    let cell=floor(x);
    return mix(grain(vec3f(cell, 2., 7.)),grain(vec3f(cell+1., 2., 7.)),
               smoothstep(0.,1.,fract(x)));
}

@fragment fn fragment(input: Fragment) -> @location(0) vec4f {
    let p = input.position;
    let strand=input.guide.w*10.92233;
    let strand_width=fwidth(strand);
    // The weave is cut in the rest pose and follows each garment
    // triangle. Its projection weights rotate with the material too.
    let cut=input.guide.xyz*(32767./16.);
    let grain_axis=cross(dpdx(cut),dpdy(cut));
    let weights=grain_axis*grain_axis/max(dot(grain_axis,grain_axis),1.e-12);
    let footprint=length(fwidth(p));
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
    let cloth=!clay && abs(surface-1.)<0.1 && cut.y>102.;
    let fine=grain(floor(select(p*3100.,cut*3.1,cloth)))*detail;
    let mm=p*studio.anatomy.x;
    let face=vec2f(abs(mm.x)*studio.anatomy.y,mm.y-1510.);
    let front=smoothstep(22.,59.,mm.z);
    let combed=hair && dot(input.guide.xyz,input.guide.xyz)>0.1;
    var fibres=0.;
    if combed {
        let bundle=line(strand*1.117);
        let wisps=line(strand*3.72+bundle*0.29)*(1.-smoothstep(0.18,0.54,strand_width));
        let filaments=line(strand*9.3+wisps*0.34)*(1.-smoothstep(0.044,0.24,strand_width));
        fibres=0.35*bundle+0.78*wisps+1.02*filaments;
        color*=exp(1.45*fibres);
    }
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
                 +0.11*pores-vec3f(0.725,0.99,1.065)*melanin;
        let brow=region(face-vec2f(0.,142.),vec2f(35.,23.));
        oil=clamp(front*(nose*1.3+cheek*0.34+brow*0.61),0.,1.);
        sheen=clamp(0.84+0.91*pores+0.85*fine-0.58*melanin+0.38*field,0.1,2.);
        n=normalize(n+vec3f(fine,pores,flush*0.35)*0.103);
        if !lip {
            let resolved=1.-smoothstep(0.12,0.51,footprint*1000.);
            let density=front*(0.37+0.51*nose+0.18*cheek+0.11*mature)*resolved;
            let q=mm.xy+vec2f(-0.27*(mm.z-90.)*clamp(mm.x/19.,-1.,1.),0.09*mm.z)
                 +vec2f(field,flush)*0.32;
            let rot=mat2x2f(0.8,0.6,-0.6,0.8);
            let large=follicle(q*1.58);
            let small=follicle((rot*q)*2.52);
            let pore=(large+0.68*vec3f(small.x,transpose(rot)*small.yz))*density;
            color*=1.-vec3f(0.42,0.49,0.53)*pore.x;
            n=normalize(n-vec3f(pore.yz*0.72,0.));
            sheen*=max(0.06,1.-pore.x);
            let marks=expression_lines(face,mm.x,0.10+0.90*mature,field,flush)*detail*front;
            color*=1.-0.226*marks.x;
            n=normalize(n-vec3f(0.,0.43*marks.y,0.));
            sheen*=1.-0.58*marks.x;
        }
        if lip {
            // Irregular furrows run across the vermilion, fanning
            // laterally towards the corners. Break up the glossy rim.
            let u=mm.x*(1.-0.011*(face.y-46.));
            let tracks=vec3f(u*1.45,mm.y*0.31,0.)+field*0.62+flush*0.34;
            let relief=noise(tracks);
            let cut=smoothstep(0.08,0.355,relief);
            let depth=detail*clamp(0.64+1.2*noise(mm*0.46),0.,1.);
            let slope=noise(tracks+vec3f(0.47,0.,0.))-noise(tracks-vec3f(0.47,0.,0.));
            n=normalize(n-vec3f(0.19*slope*depth,0.,0.));
            color*=1.-depth*(cut*0.247-0.035);
            sheen*=0.86+depth*(0.74-cut*1.4);
        }
    }
    if cloth {
        let knitted=cut.y>968. && studio.features.w<1.5;
        let fibre=noise(cut*vec3f(0.33,0.88,0.51));
        let dye=noise(cut*vec3f(0.039,0.161,0.078));
        let uv=cut+fibre*0.086;
        let thread=dot(weights,vec3f(weave(uv.zy,knitted),weave(uv.xz,knitted),weave(uv.xy,knitted)));
        // Filter the yarn away as it approaches a pixel in the distance.
        let resolved=1.-smoothstep(0.42,1.04,footprint*1000.);
        let nap=(thread*0.21+fine*0.16)*resolved;
        color*=1.+nap+dye*0.092+fibre*0.19*detail;
        sheen=1.+nap*1.8;
    }
    let side=studio.eye_light.w>0.5;
    let soft=studio.eye_light.w>1.5;
    let ambient=select(select(vec3f(0.087,0.109,0.16),vec3f(0.10,0.105,0.136),side),
                        vec3f(0.345,0.36,0.394),soft);
    let ndl=dot(n,key);
    let wrap=select(vec3f(0.10),vec3f(0.366,0.219,0.168),skin || lip);
    let direct=max(vec3f(0.),(ndl+wrap)/(1.+wrap));
    let fill=max(0.,dot(n,normalize(vec3f(0.91,0.18,0.44))));
    let rim=max(0.,dot(n,normalize(vec3f(0.85,0.44,-0.55))));
    let h=normalize(key+v);
    let ndh=clamp(dot(n,h),0.,1.);
    let edge=pow(1.-clamp(dot(n,v),0.,1.),3.);
    let bounce=vec3f(0.091,0.057,0.034)*max(0.,-n.y);
    let skylight=ambient*(1.+n.y*0.32)+vec3f(0.084,0.11,0.158)*fill+bounce;
    let shadow=mix(select(vec3f(0.065),vec3f(0.27,0.133,0.115),skin),vec3f(1.),vis);
    let diffuse=skylight+vec3f(1.386,1.398,1.43)*direct*shadow;
    var result=color*diffuse+(color*0.81+vec3f(0.16,0.19,0.24)*edge)*rim*rim;
    if skin || lip {
        // The brow occludes the fill from above and the alar groove
        // catches less bounce than the broad planes of the cheeks.
        let orbit=face-vec2f(studio.features.x,110.+0.45*studio.features.z*sign(p.x));
        let socket=region(orbit-vec2f(0.,4.),vec2f(17.,5.));
        let alar=region(face-vec2f(15.,70.),vec2f(5.,4.3));
        result*=1.-(0.16*socket+0.12*alar)*front;
        // Broad reflection from the stratum corneum, with a tighter
        // oily lobe over the nose and forehead. Keep recessed skin matte.
        let shine=select(oil,0.94,lip);
        let rough=studio.options.z;
        let power=clamp(123.+shine*114.-rough*104.,43.,340.);
        let coat=pow(ndh,power)*(0.055-0.035*rough)*(0.53+1.4*shine);
        let broad=pow(ndh,20.-rough*9.)*(0.031+0.017*shine);
        let fresnel=vec3f(0.10,0.122,0.156)*edge*max(0.,ndl);
        let occlusion=smoothstep(0.05,0.34,input.color.r);
        result+=((coat+broad)*sheen+fresnel)*vis*occlusion;
        // Grazing studio fill and a warm transition into shaded skin.
        let shoulder=max(0.,dot(n,normalize(vec3f(0.81,0.51,0.29))));
        result+=vec3f(0.014,0.02,0.031)*pow(shoulder,9.)*sheen*occlusion;
        result+=color*vec3f(0.076,0.033,0.016)*exp(-8.*ndl*ndl);
    } else if eye {
        // The cornea mirrors a curved rectangle of white diffusion cloth.
        // Its projection follows the eye normal even when the key moves.
        let ray=reflect(-v,n);
        let center=vec2f(studio.features.x-0.62,110.8+sign(p.x)*studio.features.z*0.45);
        let radius=length(face-center)/studio.features.y;
        let cornea=1.-smoothstep(5.2,8.5,radius);
        let panel=abs(ray.xy-vec2f(-0.415,0.32));
        let cone=smoothstep(0.36,0.78,ray.z);
        let box=cone*(1.-smoothstep(0.72,1.26,max(panel.x/0.146,panel.y/0.093)));
        let sky=smoothstep(0.04,0.51,ray.y)*(1.-smoothstep(0.58,0.90,ray.y));
        let cool=vec3f(0.71,0.88,1.);
        result+=cool*(box*(0.046+0.864*cornea)+sky*0.031);
        result+=vis*(pow(ndh,1120.)*(0.115+0.655*cornea)+pow(ndh,93.)*0.021);
        result+=vec3f(0.078,0.096,0.125)*edge;
    } else if hair {
        if combed {
            // Approximate two reflections from the cuticle and the tinted
            // return inside the fibre. A strand reaches peak brightness
            // when its axis is almost perpendicular to the half-vector.
            let t=normalize(input.guide.xyz);
            let perturb=0.122*fibres+0.008*fine+0.068*line(strand*0.68);
            let a=dot(t,h)+perturb;
            let main=exp(-48.*(a-0.072)*(a-0.072));
            let return_ray=exp(-20.*(a+0.13)*(a+0.13));
            let softbox=normalize(v+normalize(vec3f(0.76,0.65,0.42)));
            let b=dot(t,softbox)+perturb-0.068;
            let bounce_ray=exp(-27.*b*b);
            let exposure=smoothstep(-0.26,0.67,ndl);
            let cool=vec3f(0.965,0.95,1.);
            let tint=sqrt(color);
            let primary=(cool*0.054*main+tint*0.178*return_ray)*exposure*vis;
            let second=(cool*0.057+tint*0.049)*bounce_ray*max(0.,dot(n,softbox));
            result+= (primary+second)*max(0.05,0.86+1.98*fibres+0.12*fine);
        } else {
            result+=vec3f(0.78,0.84,1.)*pow(ndh,20.)*0.022*vis;
        }
    } else if cloth {
        // Fibres catch broad highlights at glancing angles.
        result+=sheen*(pow(ndh,14.)*0.007*vis+0.087*edge*(0.18+0.82*vis));
    } else {
        result+=pow(ndh,54.)*0.014*vis;
    }
    result*=1.+fine*select(0.084,0.,clay);
    // Smooth roll-off before the display white point. Do not clip a
    // whole cheek to the same red value on pale complexions.
    let highlight=max(result-0.59,vec3f(0.));
    let mapped=result-highlight+highlight/(1.+highlight/0.41);
    let chroma=mapped.r/max(result.r,0.001);
    return output_color(mix(mapped,result*chroma,select(0.,0.39,skin || lip)));
}
