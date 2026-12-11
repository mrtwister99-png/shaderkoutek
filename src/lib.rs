mod theme;
mod tweak;

use eframe::egui;
use eframe::egui_glow;
use eframe::glow::{self, HasContext};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
#[cfg(target_os = "android")]
use std::sync::OnceLock;

// ───────────────────────────── ukládání ─────────────────────────────

/// Cesta k uloženému projektu na Androidu (nastaví android_main).
#[cfg(target_os = "android")]
static ANDROID_SAVE_PATH: OnceLock<PathBuf> = OnceLock::new();
#[cfg(target_os = "android")]
static ANDROID_APP: OnceLock<android_activity::AndroidApp> = OnceLock::new();

fn save_path() -> Option<PathBuf> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(target_os = "android")]
    {
        ANDROID_SAVE_PATH.get().cloned()
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        Some(PathBuf::from("shader.glsl"))
    }
}

fn write_save(text: &str) {
    if let Some(p) = save_path() {
        let _ = std::fs::write(p, text);
    }
}

fn read_save() -> Option<String> {
    save_path().and_then(|p| std::fs::read_to_string(p).ok())
}

// ───────────────────────────── GLSL ─────────────────────────────

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
const GLSL_VERSION: &str = "#version 330 core\n";
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
const GLSL_VERSION: &str =
    "#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n";

const VERT_BODY: &str = "
void main() {
    vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
";

const FRAG_HEADER: &str = "uniform vec3 iResolution;
uniform float iTime;
uniform float iTimeDelta;
uniform int iFrame;
uniform vec4 iMouse;
uniform vec4 iDate;
uniform float iSampleRate;
uniform vec3 iChannelResolution[4];
uniform float iChannelTime[4];
uniform sampler2D iChannel0;
uniform sampler2D iChannel1;
uniform sampler2D iChannel2;
uniform sampler2D iChannel3;
uniform vec4 uVp;
out vec4 outColor;
";

const FOOTER_IMAGE: &str = "
void main() {
    vec4 c = vec4(0.0, 0.0, 0.0, 1.0);
    mainImage(c, gl_FragCoord.xy - uVp.xy);
    outColor = vec4(c.rgb, 1.0);
}
";

const FOOTER_BUFFER: &str = "
void main() {
    vec4 c = vec4(0.0);
    mainImage(c, gl_FragCoord.xy - uVp.xy);
    outColor = c;
}
";

/// Řádky v chybách: "0:N" = kód záložky, "1:N" = Common.
fn build_frag(common: &str, code: &str, image: bool) -> String {
    let footer = if image { FOOTER_IMAGE } else { FOOTER_BUFFER };
    format!("{GLSL_VERSION}{FRAG_HEADER}#line 1 1\n{common}\n#line 1 0\n{code}{footer}")
}

fn build_program(gl: &glow::Context, vs: &str, fs: &str) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        let mut shaders = Vec::new();
        for (kind, src) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let sh = gl.create_shader(kind)?;
            gl.shader_source(sh, src);
            gl.compile_shader(sh);
            if !gl.get_shader_compile_status(sh) {
                let log = gl.get_shader_info_log(sh);
                gl.delete_shader(sh);
                for s in shaders {
                    gl.delete_shader(s);
                }
                gl.delete_program(program);
                return Err(log);
            }
            gl.attach_shader(program, sh);
            shaders.push(sh);
        }
        gl.link_program(program);
        let ok = gl.get_program_link_status(program);
        for s in shaders {
            gl.detach_shader(program, s);
            gl.delete_shader(s);
        }
        if !ok {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(log);
        }
        Ok(program)
    }
}

// ───────────────────────────── ukázky ─────────────────────────────

const DEFAULT_SHADER: &str = "// Shadertoy styl: iResolution, iTime, iMouse, iFrame
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    float t = iTime;

    float d = length(uv);
    vec3 col = 0.5 + 0.5 * cos(t + uv.xyx * 3.0 + vec3(0.0, 2.0, 4.0));
    col *= 0.5 + 0.5 * sin(12.0 * d - 3.0 * t);
    col *= smoothstep(0.7, 0.2, d);

    fragColor = vec4(col, 1.0);
}
";

const PLASMA: &str = "void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy * 8.0;
    float t = iTime;
    float v = sin(uv.x + t) + sin(uv.y + t * 0.7)
            + sin((uv.x + uv.y + t) * 0.5)
            + sin(length(uv - 4.0) + t);
    vec3 col = 0.5 + 0.5 * cos(v + vec3(0.0, 2.1, 4.2));
    fragColor = vec4(col, 1.0);
}
";

const TUNNEL: &str = "void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    float a = atan(uv.y, uv.x);
    float r = length(uv);
    vec2 p = vec2(a / 3.14159 * 4.0, 0.3 / r + iTime);
    float c = step(0.0, sin(p.x * 3.14159) * sin(p.y * 6.28318));
    vec3 col = mix(vec3(0.05, 0.0, 0.2), vec3(0.2, 0.9, 1.0), c) * smoothstep(0.0, 0.5, r);
    fragColor = vec4(col, 1.0);
}
";

const MOUSE_GLOW: &str = "void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 m = iMouse.xy;
    if (iMouse.x == 0.0 && iMouse.y == 0.0) m = 0.5 * iResolution.xy;
    float d = length(fragCoord - m) / iResolution.y;
    vec3 col = vec3(0.02, 0.03, 0.08) + vec3(1.0, 0.5, 0.2) * 0.03 / (d + 0.02);
    col += 0.1 * sin(vec3(fragCoord.xyx / 60.0) + iTime);
    fragColor = vec4(col, 1.0);
}
";

const TRAILS: &str = "//## BUFFER A on ch=A,-,-,-
// Buffer A čte sám sebe (iChannel0 = Buffer A) = zpětná vazba z minulého snímku
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec4 prev = texture(iChannel0, uv) * 0.985;
    vec2 m = iMouse.xy;
    if (iMouse.z <= 0.0)
        m = iResolution.xy * (0.5 + 0.35 * vec2(cos(iTime * 1.3), sin(iTime * 1.7)));
    float d = length(fragCoord - m);
    vec3 col = 0.5 + 0.5 * cos(iTime + vec3(0.0, 2.0, 4.0));
    prev.rgb += col * smoothstep(24.0, 0.0, d);
    fragColor = prev;
}
//## IMAGE ch=A,-,-,-
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    fragColor = vec4(texture(iChannel0, uv).rgb, 1.0);
}
";

const NOISE_DEMO: &str = "//## IMAGE ch=N,-,-,-
// iChannel0 = textura se šumem
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec3 n = texture(iChannel0, uv * 3.0 + iTime * 0.05).rgb;
    fragColor = vec4(n, 1.0);
}
";

const HELP_TEXT: &str = include_str!("../shaders/napoveda.txt");

const BUFFER_TEMPLATE: &str = "void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    fragColor = vec4(uv, 0.5 + 0.5 * sin(iTime), 1.0);
}
";

// ───────────────────────────── projekt (passy) ─────────────────────────────

const NPASS: usize = 5; // 0 = Image, 1..=4 = Buffer A..D
const COMMON_TAB: usize = 5;
const PASS_NAMES: [&str; NPASS] = ["Image", "Buffer A", "Buffer B", "Buffer C", "Buffer D"];
const CHAN_NAMES: [&str; 6] = ["Nic", "Buffer A", "Buffer B", "Buffer C", "Buffer D", "Šum"];

#[derive(Default, Clone)]
struct Pass {
    code: String,
    enabled: bool,
    /// 0 = nic, 1..=4 = Buffer A..D, 5 = šum
    channels: [u8; 4],
    compiled_key: String,
    error: Option<String>,
}

fn chan_to_char(c: u8) -> char {
    match c {
        1..=4 => (b'A' + c - 1) as char,
        5 => 'N',
        _ => '-',
    }
}

fn char_to_chan(c: char) -> u8 {
    match c {
        'A'..='D' => c as u8 - b'A' + 1,
        'N' => 5,
        _ => 0,
    }
}

// ───────────────────────────── renderer (GL) ─────────────────────────────

#[derive(Clone, Copy)]
struct Fmt {
    internal: u32,
    ty: u32,
    linear: bool,
}

struct Target {
    tex: [glow::Texture; 2],
    fbo: [glow::Framebuffer; 2],
    /// index textury s posledním hotovým snímkem
    cur: usize,
}

#[derive(Default)]
struct Renderer {
    vao: Option<glow::VertexArray>,
    programs: [Option<glow::Program>; NPASS],
    channels: [[u8; 4]; NPASS],
    active: [bool; NPASS],
    targets: [Option<Target>; 4],
    size: (i32, i32),
    black: Option<glow::Texture>,
    noise: Option<glow::Texture>,
    fmt: Option<Fmt>,
    // údaje pro snímek
    res: [f32; 3],
    time: f32,
    delta: f32,
    frame: i32,
    mouse: [f32; 4],
    date: [f32; 4],
    steps: u32,
    reset: bool,
}

unsafe fn make_tex(gl: &glow::Context, internal: u32, ty: u32, w: i32, h: i32, linear: bool, repeat: bool, data: Option<&[u8]>) -> Option<glow::Texture> {
    unsafe {
        let tex = gl.create_texture().ok()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            internal as i32,
            w,
            h,
            0,
            glow::RGBA,
            ty,
            glow::PixelUnpackData::Slice(data),
        );
        let f = if linear { glow::LINEAR } else { glow::NEAREST } as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, f);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, f);
        let wrap = if repeat { glow::REPEAT } else { glow::CLAMP_TO_EDGE } as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, wrap);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, wrap);
        Some(tex)
    }
}

unsafe fn make_target_fbo(gl: &glow::Context, fmt: Fmt, w: i32, h: i32) -> Option<(glow::Texture, glow::Framebuffer, bool)> {
    unsafe {
        let tex = make_tex(gl, fmt.internal, fmt.ty, w, h, fmt.linear, false, None)?;
        let fbo = gl.create_framebuffer().ok()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
        let ok = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
        if ok {
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
        }
        Some((tex, fbo, ok))
    }
}

impl Renderer {
    fn new(gl: &glow::Context) -> Self {
        let vao = unsafe { gl.create_vertex_array().ok() };
        Self { vao, ..Default::default() }
    }

    unsafe fn pick_format(gl: &glow::Context) -> Fmt {
        unsafe {
            let mobile = cfg!(any(target_arch = "wasm32", target_os = "android"));
            let f32c = (glow::RGBA32F, glow::FLOAT);
            let f16c = (glow::RGBA16F, glow::HALF_FLOAT);
            let u8c = (glow::RGBA8, glow::UNSIGNED_BYTE);
            let list = if mobile { [f16c, f32c, u8c] } else { [f32c, f16c, u8c] };
            let float_linear = !mobile || gl.supported_extensions().contains("OES_texture_float_linear");
            for (internal, ty) in list {
                let linear = !(ty == glow::FLOAT && !float_linear);
                let fmt = Fmt { internal, ty, linear };
                if let Some((tex, fbo, ok)) = make_target_fbo(gl, fmt, 4, 4) {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, None);
                    gl.delete_framebuffer(fbo);
                    gl.delete_texture(tex);
                    if ok {
                        return fmt;
                    }
                }
            }
            Fmt { internal: glow::RGBA8, ty: glow::UNSIGNED_BYTE, linear: true }
        }
    }

    unsafe fn ensure_resources(&mut self, gl: &glow::Context) {
        unsafe {
            if self.fmt.is_none() {
                self.fmt = Some(Self::pick_format(gl));
            }
            if self.black.is_none() {
                self.black = make_tex(gl, glow::RGBA8, glow::UNSIGNED_BYTE, 1, 1, false, false, Some(&[0, 0, 0, 255]));
            }
            if self.noise.is_none() {
                let mut data = vec![0u8; 256 * 256 * 4];
                let mut s: u32 = 0x1234_5678;
                for b in data.iter_mut() {
                    s ^= s << 13;
                    s ^= s >> 17;
                    s ^= s << 5;
                    *b = (s >> 8) as u8;
                }
                self.noise = make_tex(gl, glow::RGBA8, glow::UNSIGNED_BYTE, 256, 256, true, true, Some(&data));
            }
        }
    }

    unsafe fn free_target(&mut self, gl: &glow::Context, k: usize) {
        unsafe {
            if let Some(t) = self.targets[k].take() {
                for i in 0..2 {
                    gl.delete_framebuffer(t.fbo[i]);
                    gl.delete_texture(t.tex[i]);
                }
            }
        }
    }

    unsafe fn ensure_targets(&mut self, gl: &glow::Context, w: i32, h: i32) {
        unsafe {
            let fmt = self.fmt.unwrap();
            if self.size != (w, h) {
                for k in 0..4 {
                    self.free_target(gl, k);
                }
                self.size = (w, h);
            }
            for k in 0..4 {
                let need = self.active[k + 1] && self.programs[k + 1].is_some();
                if !need {
                    self.free_target(gl, k);
                } else if self.targets[k].is_none() {
                    let a = make_target_fbo(gl, fmt, w, h);
                    let b = make_target_fbo(gl, fmt, w, h);
                    match (a, b) {
                        (Some((t0, f0, true)), Some((t1, f1, true))) => {
                            self.targets[k] = Some(Target { tex: [t0, t1], fbo: [f0, f1], cur: 0 });
                        }
                        (a, b) => {
                            for (t, f, _) in [a, b].into_iter().flatten() {
                                gl.delete_framebuffer(f);
                                gl.delete_texture(t);
                            }
                        }
                    }
                }
            }
        }
    }

    unsafe fn clear_targets(&mut self, gl: &glow::Context) {
        unsafe {
            for t in self.targets.iter_mut().flatten() {
                for f in t.fbo {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                    gl.clear_color(0.0, 0.0, 0.0, 0.0);
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }
                t.cur = 0;
            }
        }
    }

    fn channel_tex(&self, c: u8) -> (Option<glow::Texture>, [f32; 3]) {
        match c {
            1..=4 => match &self.targets[c as usize - 1] {
                Some(t) => (Some(t.tex[t.cur]), [self.size.0 as f32, self.size.1 as f32, 1.0]),
                None => (self.black, [1.0, 1.0, 1.0]),
            },
            5 => (self.noise, [256.0, 256.0, 1.0]),
            _ => (self.black, [1.0, 1.0, 1.0]),
        }
    }

    unsafe fn run_pass(&self, gl: &glow::Context, p: usize, res: [f32; 3], vp: [f32; 4]) {
        unsafe {
            let (Some(prog), Some(vao)) = (self.programs[p], self.vao) else {
                return;
            };
            gl.use_program(Some(prog));
            let loc = |n: &str| gl.get_uniform_location(prog, n);
            gl.uniform_3_f32(loc("iResolution").as_ref(), res[0], res[1], res[2]);
            gl.uniform_1_f32(loc("iTime").as_ref(), self.time);
            gl.uniform_1_f32(loc("iTimeDelta").as_ref(), self.delta);
            gl.uniform_1_i32(loc("iFrame").as_ref(), self.frame);
            gl.uniform_4_f32(loc("iMouse").as_ref(), self.mouse[0], self.mouse[1], self.mouse[2], self.mouse[3]);
            gl.uniform_4_f32(loc("iDate").as_ref(), self.date[0], self.date[1], self.date[2], self.date[3]);
            gl.uniform_1_f32(loc("iSampleRate").as_ref(), 44100.0);
            gl.uniform_4_f32(loc("uVp").as_ref(), vp[0], vp[1], vp[2], vp[3]);
            let mut chres = [0.0f32; 12];
            for c in 0..4 {
                let (tex, r) = self.channel_tex(self.channels[p][c]);
                chres[c * 3..c * 3 + 3].copy_from_slice(&r);
                gl.active_texture(glow::TEXTURE0 + c as u32);
                gl.bind_texture(glow::TEXTURE_2D, tex);
                gl.uniform_1_i32(loc(&format!("iChannel{c}")).as_ref(), c as i32);
            }
            gl.uniform_3_f32_slice(loc("iChannelResolution").as_ref(), &chres);
            gl.bind_vertex_array(Some(vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.use_program(None);
        }
    }

    /// Volá se uvnitř egui paint callbacku.
    fn paint(&mut self, gl: &glow::Context, screen_fbo: Option<glow::Framebuffer>, vp: [i32; 4]) {
        let (w, h) = (vp[2], vp[3]);
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            self.ensure_resources(gl);
            self.ensure_targets(gl, w, h);
            if self.reset {
                self.clear_targets(gl);
                self.reset = false;
            }
            let res = [w as f32, h as f32, 1.0];
            let stepping = std::mem::take(&mut self.steps) > 0;
            if stepping {
                gl.disable(glow::SCISSOR_TEST);
                gl.disable(glow::BLEND);
                gl.viewport(0, 0, w, h);
                for k in 1..=4usize {
                    if !self.active[k] || self.programs[k].is_none() {
                        continue;
                    }
                    let Some(t) = self.targets[k - 1].as_ref() else { continue };
                    let next = 1 - t.cur;
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(t.fbo[next]));
                    self.run_pass(gl, k, res, [0.0, 0.0, w as f32, h as f32]);
                    if let Some(t) = self.targets[k - 1].as_mut() {
                        t.cur = next;
                    }
                }
                gl.bind_framebuffer(glow::FRAMEBUFFER, screen_fbo);
                gl.viewport(vp[0], vp[1], w, h);
                gl.enable(glow::SCISSOR_TEST);
            }
            self.run_pass(gl, 0, res, [vp[0] as f32, vp[1] as f32, w as f32, h as f32]);
            for u in (1..4).rev() {
                gl.active_texture(glow::TEXTURE0 + u);
                gl.bind_texture(glow::TEXTURE_2D, None);
            }
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }
}

// ───────────────────────────── pomocné ─────────────────────────────

fn civil_date() -> [f32; 4] {
    let secs = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let days = (secs / 86400.0).floor() as i64;
    let sod = (secs - days as f64 * 86400.0) as f32;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    [y as f32, (m - 1) as f32, d as f32, sod]
}

#[cfg(target_arch = "wasm32")]
fn enable_web_extensions() {
    use eframe::wasm_bindgen::JsValue;
    let f = js_sys::Function::new_no_args(
        "var c=document.getElementById('the_canvas_id'); if(!c) return; \
         var g=c.getContext('webgl2'); if(!g) return; \
         g.getExtension('EXT_color_buffer_float'); \
         g.getExtension('EXT_color_buffer_half_float'); \
         g.getExtension('OES_texture_float_linear');",
    );
    let _ = f.call0(&JsValue::NULL);
}

#[cfg(target_arch = "wasm32")]
async fn read_web_clipboard() -> Result<String, ()> {
    let win = eframe::web_sys::window().ok_or(())?;
    let clip = win.navigator().clipboard();
    let v = wasm_bindgen_futures::JsFuture::from(clip.read_text()).await.map_err(|_| ())?;
    v.as_string().ok_or(())
}

#[cfg(target_os = "android")]
fn android_clipboard() -> Option<String> {
    use jni::objects::{JObject, JString};
    let app = ANDROID_APP.get()?;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let name = env.new_string("clipboard").ok()?;
    let svc = env
        .call_method(&activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[(&name).into()])
        .ok()?
        .l()
        .ok()?;
    let clip = env.call_method(&svc, "getPrimaryClip", "()Landroid/content/ClipData;", &[]).ok()?.l().ok()?;
    if clip.is_null() {
        return None;
    }
    let item = env
        .call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[0i32.into()])
        .ok()?
        .l()
        .ok()?;
    let cs = env
        .call_method(&item, "coerceToText", "(Landroid/content/Context;)Ljava/lang/CharSequence;", &[(&activity).into()])
        .ok()?
        .l()
        .ok()?;
    let s = env.call_method(&cs, "toString", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
    let js: JString = s.into();
    let out: String = env.get_string(&js).ok()?.into();
    Some(out)
}

/// Pozice (ve znacích) všech výskytů, bez ohledu na velikost písmen.
fn find_matches(text: &str, query: &str) -> Vec<usize> {
    let lower = |c: char| c.to_lowercase().next().unwrap_or(c);
    let hay: Vec<char> = text.chars().map(lower).collect();
    let needle: Vec<char> = query.chars().map(lower).collect();
    if needle.is_empty() || needle.len() > hay.len() {
        return Vec::new();
    }
    (0..=hay.len() - needle.len()).filter(|&i| hay[i..i + needle.len()] == needle[..]).collect()
}

#[cfg(target_os = "android")]
fn android_set_clipboard(text: &str) -> Option<()> {
    use jni::objects::JObject;
    let app = ANDROID_APP.get()?;
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let name = env.new_string("clipboard").ok()?;
    let svc = env
        .call_method(&activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[(&name).into()])
        .ok()?
        .l()
        .ok()?;
    let label = env.new_string("shader").ok()?;
    let value = env.new_string(text).ok()?;
    let clip = env
        .call_static_method(
            "android/content/ClipData",
            "newPlainText",
            "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
            &[(&label).into(), (&value).into()],
        )
        .ok()?
        .l()
        .ok()?;
    env.call_method(&svc, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[(&clip).into()]).ok()?;
    Some(())
}

// ───────────────────────────── aplikace ─────────────────────────────

type PasteInbox = Arc<Mutex<Option<Result<String, ()>>>>;

pub struct App {
    passes: [Pass; NPASS],
    common: String,
    tab: usize,
    last_edit: f64,
    clock: f64,
    status: String,
    renderer: Arc<Mutex<Renderer>>,
    paused: bool,
    paused_at: f32,
    offset: f32,
    last_time: f32,
    frame: i32,
    mouse_down: bool,
    mouse_pos: [f32; 2],
    force_compile: bool,
    font_size: f32,
    paste_inbox: PasteInbox,
    paste_open: bool,
    paste_buf: String,
    help_open: bool,
    help_filter: String,
    find_open: bool,
    find_query: String,
    find_current: usize,
    find_focus: bool,
    find_jump: bool,
    find_select: Option<(usize, usize)>,
    /// režim posuvníků ("x =")
    tweak_open: bool,
    tweak_ints: bool,
    /// rozsahy posuvníků, klíč = (záložka, pořadí čísla)
    tweak_ranges: std::collections::HashMap<(usize, usize), (f64, f64)>,
    /// kód před úpravami posuvníky (pro "Vrátit")
    tweak_backup: Option<([String; NPASS], String)>,
    last_compile: f64,
    dark: bool,
    applied_theme: Option<(bool, bool)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        #[cfg(target_arch = "wasm32")]
        enable_web_extensions();

        let saved: Option<String> = cc
            .storage
            .and_then(|s| eframe::get_value::<String>(s, "project").or_else(|| eframe::get_value::<String>(s, "code")));
        let saved = saved.or_else(read_save);
        let gl = cc.gl.as_ref().expect("OpenGL (glow) není dostupný");
        let mut app = Self {
            passes: Default::default(),
            common: String::new(),
            tab: 0,
            last_edit: 0.0,
            clock: 0.0,
            status: String::new(),
            renderer: Arc::new(Mutex::new(Renderer::new(gl))),
            paused: false,
            paused_at: 0.0,
            offset: 0.0,
            last_time: 0.0,
            frame: 0,
            mouse_down: false,
            mouse_pos: [0.0; 2],
            force_compile: true,
            font_size: 14.0,
            paste_inbox: Arc::new(Mutex::new(None)),
            paste_open: false,
            paste_buf: String::new(),
            help_open: false,
            help_filter: String::new(),
            find_open: false,
            find_query: String::new(),
            find_current: 0,
            find_focus: false,
            find_jump: false,
            find_select: None,
            tweak_open: false,
            tweak_ints: false,
            tweak_ranges: Default::default(),
            tweak_backup: None,
            last_compile: 0.0,
            dark: true,
            applied_theme: None,
        };
        if let Some(st) = cc.storage {
            app.dark = eframe::get_value::<bool>(st, "dark").unwrap_or(true);
            app.font_size = eframe::get_value::<f32>(st, "font").unwrap_or(14.0).clamp(10.0, 28.0);
        }
        theme::apply(&cc.egui_ctx, app.dark, false);
        app.applied_theme = Some((app.dark, false));
        app.load_project(&saved.unwrap_or_else(|| DEFAULT_SHADER.to_string()));
        app
    }

    // ----- projekt <-> text -----

    fn project_text(&self) -> String {
        let mut s = String::new();
        let ch = |p: &Pass| p.channels.iter().map(|&c| chan_to_char(c).to_string()).collect::<Vec<_>>().join(",");
        let body = |s: &mut String, code: &str| {
            s.push_str(code);
            if !code.ends_with('\n') {
                s.push('\n');
            }
        };
        if !self.common.trim().is_empty() {
            s.push_str("//## COMMON\n");
            body(&mut s, &self.common);
        }
        for (i, p) in self.passes.iter().enumerate() {
            if i == 0 {
                s.push_str(&format!("//## IMAGE ch={}\n", ch(p)));
            } else {
                if !p.enabled && p.code.trim().is_empty() {
                    continue;
                }
                let letter = (b'A' + i as u8 - 1) as char;
                s.push_str(&format!("//## BUFFER {letter} {} ch={}\n", if p.enabled { "on" } else { "off" }, ch(p)));
            }
            body(&mut s, &p.code);
        }
        s
    }

    fn load_project(&mut self, text: &str) {
        self.set_tweak(false);
        let has_markers = text.lines().any(|l| l.starts_with("//## "));
        for p in self.passes.iter_mut() {
            *p = Pass::default();
        }
        self.passes[0].enabled = true;
        self.common.clear();
        if !has_markers {
            self.passes[0].code = text.to_string();
        } else {
            // 0..=4 = passy, 5 = common, usize::MAX = zatím nic
            let mut cur = usize::MAX;
            for line in text.split_inclusive('\n') {
                if let Some(rest) = line.strip_prefix("//## ") {
                    let toks: Vec<&str> = rest.split_whitespace().collect();
                    cur = match toks.first().copied() {
                        Some("IMAGE") => 0,
                        Some("COMMON") => COMMON_TAB,
                        Some("BUFFER") => toks
                            .get(1)
                            .and_then(|t| t.chars().next())
                            .filter(|c| ('A'..='D').contains(c))
                            .map(|c| (c as u8 - b'A') as usize + 1)
                            .unwrap_or(usize::MAX),
                        _ => usize::MAX,
                    };
                    if cur < NPASS {
                        for t in &toks {
                            if let Some(chs) = t.strip_prefix("ch=") {
                                for (i, c) in chs.split(',').take(4).enumerate() {
                                    self.passes[cur].channels[i] = c.chars().next().map(char_to_chan).unwrap_or(0);
                                }
                            }
                        }
                        if cur > 0 {
                            self.passes[cur].enabled = toks.contains(&"on");
                        }
                    }
                    continue;
                }
                match cur {
                    COMMON_TAB => self.common.push_str(line),
                    i if i < NPASS => self.passes[i].code.push_str(line),
                    _ => {}
                }
            }
        }
        self.tab = 0;
        self.force_compile = true;
    }

    fn paste_text(&mut self, text: String) {
        self.set_tweak(false);
        if text.lines().any(|l| l.starts_with("//## ")) {
            self.load_project(&text);
        } else if self.tab == COMMON_TAB {
            self.common = text;
        } else {
            let t = self.tab;
            self.passes[t].code = text;
            if t > 0 {
                self.passes[t].enabled = true;
            }
        }
        self.force_compile = true;
    }

    fn request_paste(&mut self) {
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                Ok(t) if !t.trim().is_empty() => self.paste_text(t),
                _ => self.paste_open = true,
            }
        }
        #[cfg(target_os = "android")]
        {
            match android_clipboard() {
                Some(t) if !t.trim().is_empty() => self.paste_text(t),
                _ => self.paste_open = true,
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let inbox = self.paste_inbox.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let r = read_web_clipboard().await;
                *inbox.lock().unwrap() = Some(r);
            });
        }
    }

    // ----- čas -----

    fn now(&self) -> f32 {
        if self.paused { self.paused_at } else { self.clock as f32 - self.offset }
    }

    // ----- kompilace -----

    fn any_error(&self) -> bool {
        self.passes.iter().any(|p| p.error.is_some())
    }

    fn dirty(&self) -> bool {
        (0..NPASS).any(|i| self.pass_key(i) != self.passes[i].compiled_key)
    }

    fn pass_key(&self, i: usize) -> String {
        let want = i == 0 || self.passes[i].enabled;
        format!("{}\0{}\0{}", self.common, self.passes[i].code, want)
    }

    fn compile_dirty(&mut self, gl: &glow::Context) {
        let vert = format!("{GLSL_VERSION}{VERT_BODY}");
        let renderer = self.renderer.clone();
        let mut any = false;
        for i in 0..NPASS {
            let key = self.pass_key(i);
            if key == self.passes[i].compiled_key {
                continue;
            }
            self.passes[i].compiled_key = key;
            any = true;
            let want = i == 0 || self.passes[i].enabled;
            let mut r = renderer.lock().unwrap();
            if !want {
                if let Some(p) = r.programs[i].take() {
                    unsafe { gl.delete_program(p) };
                }
                self.passes[i].error = None;
                continue;
            }
            let frag = build_frag(&self.common, &self.passes[i].code, i == 0);
            match build_program(gl, &vert, &frag) {
                Ok(prog) => {
                    if let Some(old) = r.programs[i].replace(prog) {
                        unsafe { gl.delete_program(old) };
                    }
                    self.passes[i].error = None;
                }
                Err(e) => self.passes[i].error = Some(e),
            }
        }
        if any {
            if self.any_error() {
                self.status = "Chyba kompilace (běží poslední funkční verze)".into();
            } else {
                self.status = "OK – zkompilováno".into();
                write_save(&self.project_text());
            }
        }
    }

    fn do_reset(&mut self) {
        self.offset = self.clock as f32;
        self.paused_at = 0.0;
        self.frame = 0;
        self.renderer.lock().unwrap().reset = true;
    }

    // ----- UI -----

    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = theme::pal(self.dark);
        let compact = self.applied_theme.is_some_and(|a| a.1);
        ui.horizontal_wrapped(|ui| {
            // přehrávání
            let play = if self.paused { "▶" } else { "⏸" };
            if ui
                .add(egui::Button::new(egui::RichText::new(play).size(17.0)))
                .on_hover_text(if self.paused { "Spustit" } else { "Pozastavit" })
                .clicked()
            {
                if self.paused {
                    self.offset = self.clock as f32 - self.paused_at;
                } else {
                    self.paused_at = self.now();
                }
                self.paused = !self.paused;
            }
            if ui.button(egui::RichText::new("⏮").size(17.0)).on_hover_text("Od začátku (nuluje čas i buffery)").clicked() {
                self.do_reset();
            }
            ui.add_space(6.0);

            let compile_label = if compact { "⚡" } else { "⚡ Kompilovat" };
            let compile = egui::Button::new(egui::RichText::new(compile_label).strong().color(p.on_accent)).fill(p.accent);
            if ui.add(compile).on_hover_text("Kompilovat (Ctrl+Enter)").clicked() {
                for pass in self.passes.iter_mut() {
                    pass.compiled_key.clear();
                }
                self.force_compile = true;
            }
            ui.add_space(6.0);

            if ui.button(if compact { "📋" } else { "📋 Vložit" }).on_hover_text("Vložit ze schránky").clicked() {
                self.request_paste();
            }

            if compact {
                // na telefonu vše ostatní v jedné nabídce
                ui.menu_button("☰", |ui| {
                    ui.set_min_width(180.0);
                    ui.toggle_value(&mut self.help_open, "📖 Nápověda");
                    if ui.button("🔍 Najít v kódu").clicked() {
                        self.open_find();
                        ui.close();
                    }
                    ui.menu_button("📁 Soubor", |ui| self.menu_file(ui, ctx));
                    ui.menu_button("🎨 Předvolby", |ui| self.menu_presets(ui));
                    ui.menu_button("⚙ Nastavení", |ui| self.menu_settings(ui));
                });
            } else {
                ui.toggle_value(&mut self.help_open, "📖 Nápověda");
                ui.menu_button("📁 Soubor", |ui| self.menu_file(ui, ctx));
                ui.menu_button("🎨 Předvolby", |ui| self.menu_presets(ui));
                ui.menu_button("⚙", |ui| self.menu_settings(ui));
            }
        });
    }

    fn menu_file(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.set_min_width(200.0);
        if ui.button("Kopírovat tuto záložku").clicked() {
            let t = if self.tab == COMMON_TAB { self.common.clone() } else { self.passes[self.tab].code.clone() };
            ctx.copy_text(t);
            ui.close();
        }
        if ui.button("Kopírovat celý projekt").clicked() {
            ctx.copy_text(self.project_text());
            ui.close();
        }
        if ui.button("Vložit text ručně…").clicked() {
            self.paste_open = true;
            ui.close();
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            ui.separator();
            if ui.button("Otevřít…").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("GLSL", &["glsl", "frag", "txt"]).pick_file() {
                    if let Ok(s) = std::fs::read_to_string(p) {
                        self.load_project(&s);
                    }
                }
                ui.close();
            }
            if ui.button("Uložit jako…").clicked() {
                if let Some(p) = rfd::FileDialog::new().set_file_name("shader.glsl").save_file() {
                    let _ = std::fs::write(p, self.project_text());
                }
                ui.close();
            }
        }
    }

    fn menu_presets(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(220.0);
        for (name, src) in [
            ("Výchozí (kruhy)", DEFAULT_SHADER),
            ("Plazma", PLASMA),
            ("Tunel", TUNNEL),
            ("Myš (glow)", MOUSE_GLOW),
            ("Stopy (Buffer A feedback)", TRAILS),
            ("Šum (textura)", NOISE_DEMO),
            ("Tech Reactor Glitch", include_str!("../shaders/tech_reactor_glitch.glsl")),
            ("Glitch čtyřlístek", include_str!("../shaders/glitch_ctyrlistek.glsl")),
            ("Trippy + hvězdičky", include_str!("../shaders/trippy_hvezdicky.glsl")),
        ] {
            if ui.button(name).clicked() {
                self.load_project(src);
                ui.close();
            }
        }
    }

    fn menu_settings(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(220.0);
        ui.label(egui::RichText::new("Vzhled").strong());
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.dark, true, "🌙 Tmavý");
            ui.selectable_value(&mut self.dark, false, "☀ Světlý");
        });
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Velikost písma kódu").strong());
        ui.add(egui::Slider::new(&mut self.font_size, 10.0..=28.0));
    }

    fn tabs_ui(&mut self, ui: &mut egui::Ui) {
        let p = theme::pal(self.dark);
        let compact = self.applied_theme.is_some_and(|a| a.1);
        ui.horizontal_wrapped(|ui| {
            if compact {
                ui.spacing_mut().button_padding.x = 4.0;
                ui.spacing_mut().item_spacing.x = 2.0;
            }
            for i in 0..=COMMON_TAB {
                let name = match (i, compact) {
                    (COMMON_TAB, true) => "Com",
                    (COMMON_TAB, false) => "Common",
                    (0, _) => "Image",
                    (_, true) => ["", "A", "B", "C", "D"][i],
                    (_, false) => PASS_NAMES[i],
                };
                let mut text = egui::RichText::new(name);
                if i < NPASS && self.passes[i].error.is_some() {
                    text = egui::RichText::new(format!("● {name}")).color(p.err);
                } else if i < NPASS && i > 0 && self.passes[i].enabled {
                    text = egui::RichText::new(format!("● {name}")).color(p.ok);
                }
                if self.tab == i {
                    text = text.strong();
                }
                ui.selectable_value(&mut self.tab, i, text);
            }
            if !compact && ui.button("🔍").on_hover_text("Najít v kódu (Ctrl+F)").clicked() {
                if self.find_open {
                    self.find_open = false;
                } else {
                    self.open_find();
                }
            }
        });

        if self.tab < NPASS {
            let t = self.tab;
            let channels_ui = |this: &mut Self, ui: &mut egui::Ui| {
                if !compact {
                    ui.label(egui::RichText::new("Vstupy").weak());
                }
                for c in 0..4 {
                    let cur = this.passes[t].channels[c] as usize;
                    egui::ComboBox::from_id_salt(("chan", t, c))
                        .selected_text(if compact {
                            format!("{c}:{}", CHAN_NAMES[cur].replace("Buffer ", "").replace("Nic", "–"))
                        } else {
                            format!("{c}: {}", CHAN_NAMES[cur])
                        })
                        .width(if compact { 56.0 } else { 100.0 })
                        .show_ui(ui, |ui| {
                            for (v, name) in CHAN_NAMES.iter().enumerate() {
                                if ui.selectable_label(cur == v, *name).clicked() {
                                    this.passes[t].channels[c] = v as u8;
                                }
                            }
                        })
                        .response
                        .on_hover_text(format!("iChannel{c}"));
                }
            };
            if !compact || t > 0 {
                ui.horizontal_wrapped(|ui| {
                if t > 0 {
                    let mut en = self.passes[t].enabled;
                    if ui.checkbox(&mut en, "Aktivní").changed() {
                        self.passes[t].enabled = en;
                        if en && self.passes[t].code.trim().is_empty() {
                            self.passes[t].code = BUFFER_TEMPLATE.to_string();
                        }
                        self.force_compile = true;
                    }
                    if !compact {
                        ui.separator();
                    }
                }
                if !compact {
                    channels_ui(self, ui);
                }
                });
            }
            if compact {
                egui::CollapsingHeader::new("Vstupy (iChannel)")
                    .id_salt(("inputs", t))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| channels_ui(self, ui));
                    });
            }
            if t > 0 && !self.passes[t].enabled {
                ui.label(egui::RichText::new("Buffer je vypnutý – zapni „Aktivní“.").weak());
            }
        }
        ui.add_space(2.0);
    }

    fn editor_ui(&mut self, ui: &mut egui::Ui) {
        self.tabs_ui(ui);

        let mut errors = String::new();
        for (i, p) in self.passes.iter().enumerate() {
            if let Some(e) = &p.error {
                errors.push_str(&format!("[{}]\n{}\n", PASS_NAMES[i], e));
            }
        }
        if !errors.is_empty() {
            let p = theme::pal(self.dark);
            egui::Panel::bottom("errors")
                .resizable(true)
                .default_size(140.0)
                .frame(egui::Frame::new().fill(p.err_bg).inner_margin(egui::Margin::same(10)))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label(egui::RichText::new("Číslo před dvojtečkou: 0 = kód záložky, 1 = Common").small().weak());
                        ui.label(egui::RichText::new(errors).monospace().color(p.err));
                    });
                });
        }

        if self.tweak_open {
            self.tweak_view(ui);
            return;
        }
        if self.find_open {
            self.find_bar(ui);
        }
        self.code_view(ui);
    }

    fn set_tweak(&mut self, open: bool) {
        self.tweak_open = open;
        self.tweak_ranges.clear();
        self.tweak_backup = if open {
            self.find_open = false;
            Some((std::array::from_fn(|i| self.passes[i].code.clone()), self.common.clone()))
        } else {
            None
        };
    }

    /// Posuvníky pro všechna čísla v kódu otevřené záložky.
    fn tweak_view(&mut self, ui: &mut egui::Ui) {
        let tab = self.tab;
        let mut done = false;
        let mut revert = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong("x = posuvníky");
            ui.checkbox(&mut self.tweak_ints, "i celá čísla")
                .on_hover_text("Pozor: velký počet opakování smyčky může appku zaseknout");
            revert = ui.button("↩ Vrátit původní").clicked();
            done = ui.button("✔ Hotovo").clicked();
        });
        ui.separator();

        if revert {
            if let Some((codes, common)) = &self.tweak_backup {
                for (p, c) in self.passes.iter_mut().zip(codes) {
                    p.code.clone_from(c);
                }
                self.common.clone_from(common);
            }
        }
        if done {
            self.set_tweak(false);
            return;
        }

        let code = self.current_code().to_string();
        let literals = tweak::find_literals(&code);
        let lines: Vec<&str> = code.split('\n').collect();
        let ints = self.tweak_ints;
        let ranges = &mut self.tweak_ranges;
        // nejvýš jedna změna za snímek (po zápisu se posunou pozice dalších čísel)
        let mut change: Option<(usize, usize, String)> = None;

        egui::ScrollArea::vertical()
            .id_salt(("tweak", tab))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut last_line = 0;
                let mut shown = 0;
                for (index, lit) in literals.iter().enumerate() {
                    if lit.is_int && !ints {
                        continue;
                    }
                    shown += 1;
                    if lit.line != last_line {
                        last_line = lit.line;
                        ui.add_space(6.0);
                        let text = lines.get(lit.line - 1).map_or("", |l| l.trim());
                        ui.add(
                            egui::Label::new(egui::RichText::new(format!("{}: {}", lit.line, text)).monospace())
                                .truncate(),
                        );
                    }
                    let range = *ranges.entry((tab, index)).or_insert_with(|| tweak::default_range(lit));
                    ui.horizontal(|ui| {
                        // pár znaků před číslem, ať je jasné, které to je
                        let line_start = code[..lit.start].rfind('\n').map_or(0, |p| p + 1);
                        let before: Vec<char> = code[line_start..lit.start].chars().collect();
                        let hint: String = before[before.len().saturating_sub(14)..].iter().collect();
                        let hint = format!("{:>14}", hint.trim_start());
                        ui.label(egui::RichText::new(hint).monospace().weak());

                        let mut value = lit.value;
                        ui.spacing_mut().slider_width = (ui.available_width() - 90.0).max(80.0);
                        let mut slider = egui::Slider::new(&mut value, range.0..=range.1)
                            .clamping(egui::SliderClamping::Never);
                        slider = if lit.is_int {
                            slider.integer()
                        } else {
                            let digits = tweak::format_value(lit.value, lit, range);
                            slider.custom_formatter(move |_, _| digits.clone())
                        };
                        if ui.add(slider).changed() {
                            let new = tweak::format_value(value, lit, range);
                            if new != code[lit.start..lit.end] {
                                change = Some((lit.start, lit.end, new));
                            }
                        }
                    });
                }
                if shown == 0 {
                    ui.weak("V této záložce nejsou žádná čísla k úpravě.");
                }
            });

        if let Some((start, end, new)) = change {
            let target = if tab == COMMON_TAB { &mut self.common } else { &mut self.passes[tab].code };
            target.replace_range(start..end, &new);
        }
    }

    fn current_code(&self) -> &str {
        if self.tab == COMMON_TAB { &self.common } else { &self.passes[self.tab].code }
    }

    fn open_find(&mut self) {
        self.find_open = true;
        self.find_focus = true;
        self.find_jump = true;
    }

    /// Lišta hledání (Ctrl+F). Enter = další, Shift+Enter = předchozí, Esc = zavřít.
    fn find_bar(&mut self, ui: &mut egui::Ui) {
        let matches = find_matches(self.current_code(), &self.find_query);
        let n = matches.len();
        self.find_current = self.find_current.min(n.saturating_sub(1));
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
        ui.horizontal(|ui| {
            ui.label("🔍");
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.find_query)
                    .desired_width(160.0)
                    .hint_text("hledat v kódu"),
            );
            if self.find_focus {
                field.request_focus();
                self.find_focus = false;
            }
            if field.changed() {
                self.find_current = 0;
                self.find_jump = true;
            }
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let shift = ui.input(|i| i.modifiers.shift);
            let prev = ui.button("▲").clicked() || (enter && shift);
            let next = ui.button("▼").clicked() || (enter && !shift);
            if enter {
                field.request_focus();
            }
            if n > 0 && (next || prev) {
                self.find_current = if next { (self.find_current + 1) % n } else { (self.find_current + n - 1) % n };
                self.find_jump = true;
            }
            ui.label(if n == 0 { "0/0".to_string() } else { format!("{}/{}", self.find_current + 1, n) });
            close |= ui.button("✖").clicked();
        });
        if close {
            self.find_open = false;
            // kurzor zůstane na nalezeném místě
            let len = self.find_query.chars().count();
            self.find_select = matches.get(self.find_current).map(|&start| (start, start + len));
        }
    }

    /// Editor s čísly řádků a zvýrazněním nalezeného textu.
    fn code_view(&mut self, ui: &mut egui::Ui) {
        let tab = self.tab;
        let font = egui::FontId::monospace(self.font_size);
        let (matches, query_len) = if self.find_open {
            (find_matches(self.current_code(), &self.find_query), self.find_query.chars().count())
        } else {
            (Vec::new(), 0)
        };
        let digits = (self.current_code().split('\n').count().to_string().len()).max(2);
        let char_w = ui.fonts_mut(|f| f.glyph_width(&font, '0'));
        let gutter_w = digits as f32 * char_w + 10.0;

        let changed = egui::ScrollArea::both()
            .id_salt(("scroll", tab))
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let (gutter, _) = ui.allocate_exact_size(egui::vec2(gutter_w, 0.0), egui::Sense::hover());
                    let min_size = ui.available_size();
                    let code = if tab == COMMON_TAB { &mut self.common } else { &mut self.passes[tab].code };
                    let (dark, hl_font) = (self.dark, font.clone());
                    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| {
                        let job = theme::highlight(text.as_str(), &hl_font, dark, wrap);
                        ui.fonts_mut(|f| f.layout_job(job))
                    };
                    let output = egui::TextEdit::multiline(code)
                        .id_salt(("code", tab))
                        .font(font.clone())
                        .code_editor()
                        .layouter(&mut layouter)
                        .desired_width(f32::INFINITY)
                        .desired_rows(40)
                        .min_size(min_size)
                        .lock_focus(true)
                        .show(ui);

                    // pruh s čísly řádků
                    let pal = theme::pal(dark);
                    let gutter_rect = egui::Rect::from_min_max(
                        egui::pos2(gutter.left() - 4.0, output.response.rect.top()),
                        egui::pos2(gutter.right() + ui.spacing().item_spacing.x - 2.0, output.response.rect.bottom()),
                    );
                    ui.painter().rect_filled(gutter_rect, 0.0, pal.gutter_bg);
                    ui.painter().vline(gutter_rect.right(), gutter_rect.y_range(), egui::Stroke::new(1.0, pal.border));

                    // čísla řádků (zalomený řádek číslo nedostane)
                    let color = pal.weak;
                    let mut line = 1;
                    let mut new_line = true;
                    for row in &output.galley.rows {
                        if new_line {
                            ui.painter().text(
                                egui::pos2(gutter.right() - 4.0, output.galley_pos.y + row.pos.y),
                                egui::Align2::RIGHT_TOP,
                                line.to_string(),
                                font.clone(),
                                color,
                            );
                        }
                        new_line = row.ends_with_newline;
                        if new_line {
                            line += 1;
                        }
                    }

                    // zvýraznění nalezených výskytů
                    for (k, &start) in matches.iter().enumerate() {
                        let a = output.galley.pos_from_cursor(egui::text::CCursor::new(start));
                        let b = output.galley.pos_from_cursor(egui::text::CCursor::new(start + query_len));
                        let rect = if (a.min.y - b.min.y).abs() < 1.0 {
                            egui::Rect::from_min_max(a.min, b.max)
                        } else {
                            a.expand2(egui::vec2(4.0, 0.0))
                        }
                        .translate(output.galley_pos.to_vec2());
                        let current = k == self.find_current;
                        let fill = if current {
                            egui::Color32::from_rgba_unmultiplied(255, 130, 0, 110)
                        } else {
                            egui::Color32::from_rgba_unmultiplied(255, 220, 0, 60)
                        };
                        ui.painter().rect_filled(rect, 2.0, fill);
                        if current && self.find_jump {
                            ui.scroll_to_rect(rect, Some(egui::Align::Center));
                            self.find_jump = false;
                        }
                    }

                    let changed = output.response.changed();
                    if let Some((a, b)) = self.find_select.take() {
                        let id = output.response.id;
                        let mut state = output.state;
                        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                            egui::text::CCursor::new(a),
                            egui::text::CCursor::new(b),
                        )));
                        state.store(ui.ctx(), id);
                        ui.ctx().memory_mut(|m| m.request_focus(id));
                    }
                    changed
                })
                .inner
            })
            .inner;
        if changed {
            self.last_edit = self.clock;
        }
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect().size();
        let mut open = true;
        egui::Window::new("📖 Nápověda")
            .open(&mut open)
            .default_size([(screen.x - 32.0).min(640.0), (screen.y - 120.0).min(520.0)])
            .max_size([screen.x - 16.0, screen.y - 60.0])
            .show(ctx, |ui| {
                ui.weak("Vysvětlivky jsou v komentářích, ostatní je kód, který v appce funguje. Text jde označit a zkopírovat.");
                ui.horizontal(|ui| {
                    ui.label("🔍");
                    ui.add(egui::TextEdit::singleline(&mut self.help_filter).hint_text("hledat, např. smoothstep"));
                    if ui.button("✖").clicked() {
                        self.help_filter.clear();
                    }
                });
                ui.separator();
                let needle = self.help_filter.trim().to_lowercase();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let mut found = false;
                    let lines: Vec<&str> = HELP_TEXT.lines().collect();
                    // hledá se po blocích (oddělených prázdným řádkem), aby byla vidět celá funkce
                    for block in lines.split(|l| l.trim().is_empty()) {
                        if !needle.is_empty() && !block.iter().any(|l| l.to_lowercase().contains(&needle)) {
                            continue;
                        }
                        found = true;
                        for line in block {
                            let mut text = egui::RichText::new(*line).monospace();
                            if line.starts_with("// ==") || line.starts_with("// --") {
                                text = text.strong().color(ui.visuals().hyperlink_color);
                            }
                            ui.label(text);
                        }
                        ui.add_space(8.0);
                    }
                    if !found {
                        ui.weak("Nic nenalezeno.");
                    }
                });
            });
        self.help_open = open;
    }

    fn preview_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, t: f32, delta: f32) {
        let outer = ui.available_rect_before_wrap();
        let rect = outer.shrink(10.0);
        let resp = ui.allocate_rect(rect, egui::Sense::click_and_drag());
        let ppp = ctx.pixels_per_point();
        let (w, h) = (rect.width() * ppp, rect.height() * ppp);

        // myš v pixelech, počátek vlevo dole (jako Shadertoy)
        if let Some(p) = resp.interact_pointer_pos() {
            if resp.is_pointer_button_down_on() {
                self.mouse_down = true;
                self.mouse_pos = [(p.x - rect.left()) * ppp, (rect.bottom() - p.y) * ppp];
            }
        }
        if !resp.is_pointer_button_down_on() {
            self.mouse_down = false;
        }

        {
            let mut r = self.renderer.lock().unwrap();
            r.res = [w, h, 1.0];
            r.time = t;
            r.delta = delta;
            r.frame = self.frame;
            r.mouse = [
                self.mouse_pos[0],
                self.mouse_pos[1],
                if self.mouse_down { self.mouse_pos[0] } else { 0.0 },
                if self.mouse_down { self.mouse_pos[1] } else { 0.0 },
            ];
            r.date = civil_date();
            for i in 0..NPASS {
                r.channels[i] = self.passes[i].channels;
                r.active[i] = i == 0 || self.passes[i].enabled;
            }
            r.steps = if self.paused { 0 } else { 1 };
        }

        let state = self.renderer.clone();
        let cb = egui_glow::CallbackFn::new(move |info, painter| {
            let vp = info.viewport_in_pixels();
            let mut r = state.lock().unwrap();
            r.paint(
                painter.gl(),
                painter.intermediate_fbo(),
                [vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px],
            );
        });
        ui.painter().add(egui::PaintCallback { rect, callback: Arc::new(cb) });
        ui.painter().rect_stroke(
            rect.expand(1.0),
            2.0,
            egui::Stroke::new(1.0, theme::pal(self.dark).border),
            egui::StrokeKind::Outside,
        );
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        self.clock = ctx.input(|i| i.time);
        let narrow_now = ui.available_width() < 800.0;
        if self.applied_theme != Some((self.dark, narrow_now)) {
            theme::apply(ctx, self.dark, narrow_now);
            self.applied_theme = Some((self.dark, narrow_now));
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            self.open_find();
        }
        let t = self.now();
        let delta = (t - self.last_time).max(0.0);
        self.last_time = t;

        // vložení z asynchronní schránky (web)
        let inbox = self.paste_inbox.lock().unwrap().take();
        match inbox {
            Some(Ok(text)) if !text.trim().is_empty() => self.paste_text(text),
            Some(_) => self.paste_open = true,
            None => {}
        }

        // live kompilace s debounce
        if self.dirty() {
            // u posuvníků kompiluj průběžně, při psaní až po chvíli klidu
            let wait = Duration::from_millis(if self.tweak_open { 100 } else { 300 });
            let since = if self.tweak_open { self.last_compile } else { self.last_edit };
            if self.force_compile || self.clock - since >= wait.as_secs_f64() {
                if let Some(gl) = frame.gl() {
                    let gl = gl.clone();
                    self.compile_dirty(&gl);
                    self.last_compile = self.clock;
                    self.force_compile = false;
                }
            } else {
                ctx.request_repaint_after(wait);
            }
        } else {
            self.force_compile = false;
        }

        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) {
            for p in self.passes.iter_mut() {
                p.compiled_key.clear();
            }
            self.force_compile = true;
        }

        egui::Panel::top("bar").show(ui, |ui| self.toolbar(ui, ctx));

        let pal = theme::pal(self.dark);
        egui::Panel::bottom("status")
            .frame(egui::Frame::new().fill(pal.bar_bg).inner_margin(egui::Margin::symmetric(12, 6)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let color = if self.any_error() { pal.err } else { pal.ok };
                    ui.label(egui::RichText::new("●").color(color));
                    let compact = self.applied_theme.is_some_and(|a| a.1);
                    let status = match (compact, self.any_error()) {
                        (true, true) => "Chyba",
                        (true, false) => "OK",
                        _ if self.status.is_empty() => "Připraveno",
                        _ => self.status.as_str(),
                    };
                    ui.label(egui::RichText::new(status).color(color));
                    let fps = 1.0 / ctx.input(|i| i.unstable_dt).max(1e-4);
                    let info = if ui.available_width() > 430.0 {
                        format!("t {t:.1}s · snímek {} · {fps:.0} FPS", self.frame)
                    } else {
                        format!("{fps:.0} FPS")
                    };
                    if ui.available_width() > 150.0 {
                        ui.label(egui::RichText::new(info).monospace().color(pal.weak));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = egui::RichText::new(" x = ").monospace().strong();
                        if ui
                            .selectable_label(self.tweak_open, label)
                            .on_hover_text("Posuvníky pro čísla v kódu")
                            .clicked()
                        {
                            self.set_tweak(!self.tweak_open);
                        }
                    });
                });
            });

        let narrow = ui.available_width() < 800.0;
        if narrow {
            let h = ui.available_height() * 0.30;
            let bg = ui.visuals().panel_fill;
            egui::Panel::top("preview").exact_size(h).frame(egui::Frame::NONE.fill(bg)).show(ui, |ui| {
                self.preview_ui(ui, ctx, t, delta);
            });
            egui::CentralPanel::default().show(ui, |ui| self.editor_ui(ui));
        } else {
            egui::Panel::left("editor").resizable(true).default_size(560.0).show(ui, |ui| self.editor_ui(ui));
            let bg = ui.visuals().panel_fill;
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(bg)).show(ui, |ui| {
                self.preview_ui(ui, ctx, t, delta);
            });
        }

        if self.help_open {
            self.help_window(ctx);
        }

        // ruční vkládání (záloha, když schránku nejde číst přímo)
        if self.paste_open {
            let mut open = true;
            let mut apply = false;
            egui::Window::new("Vložit text").open(&mut open).collapsible(false).show(ctx, |ui| {
                ui.label("Vlož sem kód (podrž prst → Vložit) a stiskni „Použít“.");
                ui.add(egui::TextEdit::multiline(&mut self.paste_buf).code_editor().desired_rows(8).desired_width(f32::INFINITY));
                if ui.button("Použít").clicked() {
                    apply = true;
                }
            });
            if apply {
                let text = std::mem::take(&mut self.paste_buf);
                if !text.trim().is_empty() {
                    self.paste_text(text);
                }
                open = false;
            }
            self.paste_open = open;
        }

        // na Androidu pošli kopírovaný text do systémové schránky
        #[cfg(target_os = "android")]
        for cmd in ctx.output(|o| o.commands.clone()) {
            if let egui::OutputCommand::CopyText(text) = cmd {
                let _ = android_set_clipboard(&text);
            }
        }

        if !self.paused {
            self.frame += 1;
        }
        ctx.request_repaint();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let text = self.project_text();
        eframe::set_value(storage, "project", &text);
        eframe::set_value(storage, "dark", &self.dark);
        eframe::set_value(storage, "font", &self.font_size);
        write_save(&text);
    }

    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        write_save(&self.project_text());
        if let (Some(gl), Ok(r)) = (gl, self.renderer.lock()) {
            unsafe {
                for p in r.programs.iter().flatten() {
                    gl.delete_program(*p);
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    if let Some(dir) = app.internal_data_path() {
        let _ = ANDROID_SAVE_PATH.set(dir.join("shader.glsl"));
    }
    let _ = ANDROID_APP.set(app.clone());
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native("Shader Lab", options, Box::new(|cc| Ok(Box::new(App::new(cc)))));
}
