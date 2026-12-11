//## IMAGE ch=-,-,-,-
// GLITCH ČTYŘLÍSTEK – Shadertoy (Image tab)
// Vrstvy: 1) pozadí (mřížka + pulzující kruhy + rozbitý oblouk)
//         2) okolí (digitální déšť + obíhající mini čtyřlístky)
//         3) hlavní glitch čtyřlístek uprostřed (trhání pásů + RGB split)
//         4) scanlines + glitch bloky + zrno + vignette

float hash(vec2 p){
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float dot2(vec2 v){ return dot(v, v); }

// srdce (iq) – špička v (0,0), laloky nahoru
float sdHeart(vec2 p){
    p.x = abs(p.x);
    if (p.y + p.x > 1.0)
        return sqrt(dot2(p - vec2(0.25, 0.75))) - sqrt(2.0) / 4.0;
    return sqrt(min(dot2(p - vec2(0.0, 1.0)),
                    dot2(p - 0.5 * max(p.x + p.y, 0.0)))) * sign(p.x - p.y);
}

// čtyřlístek = 4 srdce otočená po 90°; vrací (vzdálenost, vzdálenost k žilce listu)
vec2 clover(vec2 p, float s){
    float d = 1e5, v = 1e5;
    for (int i = 0; i < 4; i++){
        float a = float(i) * 1.5708;
        float c = cos(a), sn = sin(a);
        vec2 q = mat2(c, -sn, sn, c) * p;
        d = min(d, sdHeart(q / s) * s);
        v = min(v, length(vec2(q.x, q.y - clamp(q.y, 0.0, 0.75 * s))));
    }
    return vec2(d, v);
}

mat2 rot(float a){ return mat2(cos(a), -sin(a), sin(a), cos(a)); }

// VRSTVA 3: hlavní čtyřlístek (vrací premultiplied rgb + alpha)
vec4 mainClover(vec2 p, float t, float g){
    // pulzování a vrtění
    p /= 1.0 + 0.03 * sin(t * 2.0) + 0.06 * g;
    p = rot(0.05 * sin(t * 1.3) + g * 0.12 * (hash(vec2(floor(t * 15.0), 2.0)) - 0.5)) * p;

    // trhání vodorovných pásů
    float row = floor(p.y * 34.0);
    float blk = hash(vec2(row, floor(t * 9.0)));
    p.x += (blk > 0.86 ? (blk - 0.93) * 0.6 * (0.4 + g * 1.5) : 0.0);

    vec2 cv = clover(p, 0.42);
    float d = cv.x;

    // stonek (lehce zahnutý)
    vec2 q = p - vec2(0.0, -0.02);
    q.x -= 0.3 * q.y * q.y;
    float ds = length(vec2(q.x, q.y - clamp(q.y, -0.9, 0.0))) - 0.03;
    d = min(d, ds);

    float a = smoothstep(0.004, -0.004, d);
    float edge = exp(-abs(d) * 55.0);
    float vein = exp(-cv.y * 70.0) * a;

    // výplň: gradient tmavá -> jasná zelená + pásy
    vec3 fill = mix(vec3(0.02, 0.30, 0.10), vec3(0.20, 0.95, 0.45),
                    clamp(length(p) / 0.5, 0.0, 1.0));
    fill *= 0.8 + 0.2 * sin(p.y * 90.0 + t * 6.0);

    vec3 rgb = fill * a
             + edge * vec3(0.45, 1.0, 0.85) * 0.9
             + vein * vec3(0.75, 1.0, 0.85);
    return vec4(rgb, clamp(a + edge * 0.8, 0.0, 1.0));
}

void mainImage(out vec4 O, in vec2 F){
    vec2 R = iResolution.xy;
    vec2 uv = (F - 0.5 * R) / min(R.x, R.y) * 2.0;
    float t = iTime;
    float g = step(0.86, hash(vec2(floor(t * 6.0), 1.0)));   // záblesky glitche

    // ===== VRSTVA 1: pozadí =====
    float r = length(uv);
    float ang = atan(uv.y, uv.x);
    vec3 bg = vec3(0.0, 0.015, 0.02);

    vec2 gr = abs(fract(uv * 6.0) - 0.5);                    // jemná mřížka
    bg += vec3(0.0, 0.10, 0.08) * smoothstep(0.48, 0.5, max(gr.x, gr.y)) * exp(-r * 0.8);

    float ring = pow(0.5 + 0.5 * sin(r * 16.0 - t * 2.0), 8.0); // pulzující kruhy
    bg += vec3(0.0, 0.35, 0.28) * ring * exp(-r * 1.4) * 0.6;

    // rozbitý oblouk kolem (segmenty náhodně zhasínají)
    float seg = floor((ang + 3.14159) / 6.28318 * 18.0);
    float on = step(0.45, hash(vec2(seg, floor(t * 3.0))));
    bg += vec3(0.4, 1.0, 0.8) * smoothstep(0.012, 0.0, abs(r - 0.85)) * on * 0.8;

    // ===== VRSTVA 2: okolí =====
    // digitální déšť (padající čtverečky)
    float cw = R.x / 48.0;
    float cx = floor(F.x / cw);
    float colh = hash(vec2(cx, 1.0));
    float sp = 0.15 + colh * 0.5;
    float k = fract(F.y / R.y + t * sp + colh);
    float inner = step(abs(fract(F.x / cw) - 0.5), 0.32) * step(abs(fract(F.y / cw) - 0.5), 0.32);
    float rain = pow(1.0 - k, 5.0) * inner
               * step(0.4, hash(vec2(cx, floor(F.y / cw)))) * step(0.55, colh);
    bg += mix(vec3(0.1, 0.9, 0.4), vec3(0.8, 1.0, 0.9), step(0.97, k)) * rain * 0.6;

    // obíhající mini čtyřlístky
    for (int i = 0; i < 6; i++){
        float fi = float(i);
        float dir = mod(fi, 2.0) < 1.0 ? 1.0 : -1.0;
        float a = t * 0.4 * dir + fi * 1.0472;
        float rad = 0.72 + 0.1 * sin(t + fi * 2.0);
        vec2 pp = rot(t * dir * 1.5) * (uv - rad * vec2(cos(a), sin(a)));
        float s = 0.05 + 0.012 * mod(fi, 3.0);
        float d = clover(pp, s).x;
        vec3 mc = mod(fi, 2.0) < 1.0 ? vec3(0.2, 1.0, 0.5) : vec3(0.5, 1.0, 0.95);
        bg += mc * (smoothstep(0.004, -0.004, d) * 0.7 + exp(-max(d, 0.0) * 35.0) * 0.35);
    }

    // záblesk při glitchi
    bg += vec3(0.0, 0.05, 0.03) * g;

    // ===== VRSTVA 3: hlavní čtyřlístek + RGB split =====
    float ab = 0.006 + 0.05 * g + 0.005 * sin(t * 3.0);
    vec4 c0 = mainClover(uv + vec2(ab, 0.0), t, g);
    vec4 c1 = mainClover(uv, t, g);
    vec4 c2 = mainClover(uv - vec2(ab, 0.0), t, g);
    vec3 col;
    col.r = bg.r * (1.0 - c0.a) + c0.r;
    col.g = bg.g * (1.0 - c1.a) + c1.g;
    col.b = bg.b * (1.0 - c2.a) + c2.b;

    // ===== VRSTVA 4: post efekty =====
    col *= 0.88 + 0.12 * sin(F.y * 1.6 + t * 18.0);           // scanlines
    vec2 b = floor(F / (R / vec2(14.0, 9.0)));
    float bh = hash(b + floor(t * 5.0));
    if (bh > 0.97) col += vec3(0.0, 0.14, 0.12);               // blikající bloky
    col *= 1.0 - 0.45 * dot(uv * 0.6, uv * 0.6);               // vignette
    col += (hash(F + t) - 0.5) * 0.05;                         // zrno
    col = smoothstep(0.0, 1.0, col);

    O = vec4(col, 1.0);
}
