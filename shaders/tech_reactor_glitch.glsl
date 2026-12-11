// TECH REACTOR GLITCH – Shadertoy (Image tab)
// Šedo-černé pozadí, geometrické čáry výrazně světle modré, efekty žluté.
// Vrstvy: 1) pozadí (beton + mřížka)  2) modrá geometrie (polygony, paprsky, tikání, scan)
//         3) žluté efekty (radar, jiskry, pulzy, glitch pruhy, křížky)  4) HUD (rohy, pravítko, equalizer)
//         5) glitch (trhání pásů, pixelace, RGB split)  6) post (scanlines, zrno, vignette, tonemap)
// Při startu se geometrie během pár vteřin "rozvine" od středu.

#define PI 3.14159265
#define TAU 6.28318530

const vec3 BLUE = vec3(0.35, 0.80, 1.00);   // výrazná světle modrá
const vec3 YEL  = vec3(1.00, 0.85, 0.20);   // žlutá

float hash(vec2 p){
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float noise(vec2 p){
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x),
               mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

float fbm(vec2 p){
    float v = 0.0, a = 0.5;
    for (int i = 0; i < 4; i++){
        v += a * noise(p);
        p = p * 2.03 + 17.1;
        a *= 0.5;
    }
    return v;
}

mat2 rot(float a){ return mat2(cos(a), -sin(a), sin(a), cos(a)); }

// pravidelný n-úhelník (apothem = r)
float ngon(vec2 p, float n, float r){
    float a = atan(p.y, p.x) + PI;
    float s = TAU / n;
    return cos(floor(0.5 + a / s) * s - a) * length(p) - r;
}

float lineAA(float d, float w){ return 1.0 - smoothstep(0.0, w, abs(d)); }

vec3 scene(vec2 uv, vec2 F, vec2 R, float t, float g){
    float r = length(uv);
    float ang = atan(uv.y, uv.x);

    // ===== VRSTVA 1: pozadí =====
    vec3 col = mix(vec3(0.15, 0.155, 0.165), vec3(0.02, 0.022, 0.027), smoothstep(0.0, 1.7, r));
    col += (fbm(uv * 3.0 + t * 0.02) - 0.5) * 0.06;                  // beton / zrnitost

    vec2 g1 = abs(fract(uv * 12.0) - 0.5);                            // jemná mřížka
    float gl = max(lineAA(0.5 - g1.x, 0.02), lineAA(0.5 - g1.y, 0.02));
    vec2 g2 = abs(fract(uv * 3.0) - 0.5);                             // hlavní mřížka
    float gl2 = max(lineAA(0.5 - g2.x, 0.015), lineAA(0.5 - g2.y, 0.015));
    col += BLUE * (gl * 0.025 + gl2 * 0.06) * (1.0 - smoothstep(0.0, 1.5, r));

    // rozvinutí při startu
    float rvl = smoothstep(0.0, 3.5, t) * 1.8;
    float mask = 1.0 - smoothstep(rvl - 0.08, rvl, r);

    float b = 0.0;   // modré čáry
    float y = 0.0;   // žluté efekty

    // ===== VRSTVA 2: modrá geometrie =====
    // rotující polygony (trojúhelník ... sedmiúhelník), sudé jsou čárkované
    for (int i = 0; i < 5; i++){
        float fi = float(i);
        float n = 3.0 + fi;
        float rr = 0.22 + fi * 0.16;
        float dir = mod(fi, 2.0) < 1.0 ? 1.0 : -1.0;
        vec2 q = rot(t * 0.16 * dir * (1.0 + 0.25 * fi) + fi * 0.7) * uv;
        float d = ngon(q, n, rr);
        float ln = lineAA(d, 0.004);
        if (mod(fi, 2.0) >= 1.0){
            float da = atan(q.y, q.x);
            ln *= step(0.3, fract(da / TAU * (10.0 + fi * 4.0) + t * 0.3 * dir));
        }
        b += ln * 0.9 + exp(-abs(d) * 45.0) * 0.10;

        // vrcholy: modré body + žlutá jiskra běhající po vrcholech
        float rv = rr / cos(PI / n);
        float s = TAU / n;
        float act = mod(floor(t * 2.0 + fi * 1.7), n);
        for (int k = 0; k < 7; k++){
            float fk = float(k);
            if (fk < n){
                float av = (fk + 0.5) * s - PI;
                float dv = length(q - rv * vec2(cos(av), sin(av)));
                b += (1.0 - smoothstep(0.008, 0.012, dv)) * 0.9;
                if (abs(fk - act) < 0.5){
                    y += exp(-dv * 45.0) * 1.4 + (1.0 - smoothstep(0.010, 0.016, dv));
                }
            }
        }
    }

    // radiální paprsky s putujícími pulzy
    float sa = ang / TAU * 24.0;
    float sd = abs(fract(sa + 0.5) - 0.5) * r * TAU / 24.0;
    float spoke = lineAA(sd, 0.0025) * smoothstep(0.10, 0.14, r) * (1.0 - smoothstep(0.90, 1.0, r));
    float pulse = step(0.55, fract(r * 14.0 - t * 0.9 + hash(vec2(floor(sa + 0.5), 3.0)) * 7.0));
    b += spoke * (0.15 + 0.6 * pulse);

    // kruhy + tikání (jako úhloměr)
    b += lineAA(r - 0.94, 0.003) * 0.6 + lineAA(r - 1.00, 0.002) * 0.3;
    float ta = ang / TAU * 144.0;
    float tsec = abs(fract(ta + 0.5) - 0.5) * r * TAU / 144.0;
    float major = step(mod(floor(ta + 0.5), 6.0), 0.5);
    float rin = smoothstep(0.94, 0.945, r) * (1.0 - smoothstep(0.975 + 0.02 * major, 0.98 + 0.02 * major, r));
    b += lineAA(tsec, 0.0018) * rin * (0.5 + 0.5 * major);

    // vodorovný scan bar s tikáním
    float sy = mod(t * 0.35, 3.0) - 1.5;
    b += exp(-abs(uv.y - sy) * 70.0) * 0.30
       + lineAA(uv.y - sy, 0.003) * 0.7 * step(0.5, fract(uv.x * 40.0) + 0.3);

    // středový kříž
    b += lineAA(uv.x, 0.002) * step(abs(uv.y), 0.08) + lineAA(uv.y, 0.002) * step(abs(uv.x), 0.08);

    // ===== VRSTVA 3: žluté efekty =====
    // radar: svítící "ocas" za rotující čarou
    float dl = mod(t * 0.9 - ang, TAU);
    float inR = step(r, 0.94) * smoothstep(0.10, 0.20, r);
    y += (exp(-dl * 2.2) * 0.22 + exp(-dl * 80.0) * 0.8) * inR;

    // rotující žlutý oblouk
    float da2 = mod(ang + t * 1.3, TAU);
    y += lineAA(r - 0.62, 0.006) * step(da2, 1.1) * (1.0 - da2 / 1.1);

    // jádro: pulzující záře + prstenec
    y += exp(-r * 16.0) * (0.6 + 0.4 * sin(t * 4.0)) * 1.2 + lineAA(r - 0.05, 0.006) * 0.6;

    // dva expandující prstence
    for (int i = 0; i < 2; i++){
        float ph = fract(t * 0.35 + float(i) * 0.5);
        y += lineAA(r - ph * 0.94, 0.005) * (1.0 - ph) * 0.8;
    }

    // blikající žluté křížky roztroušené po ploše
    vec2 cp = uv * 4.0;
    vec2 cid = floor(cp);
    vec2 cf = fract(cp) - 0.5;
    float ch = hash(cid + 9.1);
    if (ch > 0.82){
        cf -= (vec2(hash(cid + 1.0), hash(cid + 2.0)) - 0.5) * 0.5;
        float blink = step(0.5, sin(t * 3.0 + ch * 30.0));
        float cr = min(abs(cf.x), abs(cf.y));
        float cm = max(abs(cf.x), abs(cf.y));
        y += (1.0 - smoothstep(0.0, 0.012, cr)) * (1.0 - smoothstep(0.05, 0.09, cm)) * blink * 0.9;
    }

    // žluté glitch pruhy
    for (int i = 0; i < 3; i++){
        float fi = float(i);
        float sl = floor(t * 7.0 + fi * 3.0);
        if (hash(vec2(sl, fi)) > 0.55){
            float yc = (hash(vec2(sl, fi + 10.0)) * 2.0 - 1.0) * 1.1;
            float hh = 0.004 + 0.02 * hash(vec2(sl, fi + 20.0));
            float xc = (hash(vec2(sl, fi + 30.0)) * 2.0 - 1.0) * 0.8;
            float ww = 0.10 + 0.5 * hash(vec2(sl, fi + 40.0));
            float m = step(abs(uv.y - yc), hh) * step(abs(uv.x - xc), ww);
            y += m * (0.5 + 0.5 * step(0.5, fract(uv.x * 60.0)));
        }
    }

    // ===== VRSTVA 4: HUD (v pixelových souřadnicích) =====
    float mn = min(R.x, R.y);
    vec2 pe = min(F, R - F);
    float mpx = 0.045 * mn;
    float L = 0.14 * mn;
    float bh = 0.0, yh = 0.0;

    // rohové závorky + žlutý blikající bod v rohu
    bh += max(step(abs(pe.x - mpx), 1.5) * step(mpx - 1.5, pe.y) * step(pe.y, mpx + L),
              step(abs(pe.y - mpx), 1.5) * step(mpx - 1.5, pe.x) * step(pe.x, mpx + L)) * 0.9;
    yh += step(length(pe - vec2(mpx)), 4.0) * (0.5 + 0.5 * sin(t * 5.0));

    // pravítko nahoře a dole
    float cw = R.x / 48.0;
    float tick = step(fract(F.x / cw) * cw, 1.6);
    float tall = step(mod(floor(F.x / cw), 6.0), 0.5);
    bh += tick * step(mpx * 0.25, pe.y) * step(pe.y, mpx * (0.5 + 0.25 * tall)) * 0.7;

    // equalizer dole uprostřed (špičky žlutě)
    float xn = F.x / R.x;
    float ex = floor(F.x / cw);
    float eh = (0.02 + 0.08 * noise(vec2(ex * 0.6, t * 3.0))) * mn;
    float base = mpx * 1.9;
    float inBar = step(base, F.y) * step(F.y, base + eh) * step(fract(F.x / cw), 0.65)
                * step(fract((F.y - base) / (cw * 0.5)), 0.6) * step(0.25, xn) * step(xn, 0.75);
    float peak = step(base + eh - cw * 0.5, F.y);
    bh += inBar * (1.0 - peak) * 0.8;
    yh += inBar * peak;

    // složení
    col += BLUE * (b * mask + bh) + YEL * (y * mask + yh);
    return col;
}

void mainImage(out vec4 O, in vec2 F){
    vec2 R = iResolution.xy;
    float S = min(R.x, R.y) * 0.5;
    float t = iTime;
    vec2 uv = (F - 0.5 * R) / S;

    // ===== VRSTVA 5: glitch =====
    float g = step(0.87, hash(vec2(floor(t * 6.0), 1.0)));          // záblesky

    float row = floor(F.y / (R.y / 30.0));                           // trhání pásů
    float blk = hash(vec2(row, floor(t * 8.0)));
    float sh = (blk > 0.86 ? (blk - 0.93) * 0.5 * (0.3 + g * 1.5) : 0.0);

    float bandY = hash(vec2(floor(t * 5.0), 7.0)) * 2.0 - 1.0;       // pixelace pásu
    if (g > 0.5 && abs(uv.y - bandY) < 0.12) uv = floor(uv * 18.0) / 18.0;

    uv.x += sh;
    uv.y += g * (hash(vec2(floor(t * 12.0), 5.0)) - 0.5) * 0.08;     // svislý skok
    vec2 F2 = F + vec2(sh * S, 0.0);

    float ab = 0.003 + 0.028 * g + 0.003 * sin(t * 3.0);             // RGB split
    vec3 col;
    col.r = scene(uv + vec2(ab, 0.0), F2 + vec2(ab * S, 0.0), R, t, g).r;
    col.g = scene(uv,                 F2,                     R, t, g).g;
    col.b = scene(uv - vec2(ab, 0.0), F2 - vec2(ab * S, 0.0), R, t, g).b;

    // ===== VRSTVA 6: post =====
    col *= 0.90 + 0.10 * sin(F.y * 1.5 + t * 14.0);                  // scanlines
    float nl = step(0.992, hash(vec2(floor(F.y / 2.0), floor(t * 30.0))));
    col += nl * g * 0.15;                                            // šumové čáry při glitchi
    col *= 1.0 - 0.45 * dot(uv * 0.55, uv * 0.55);                   // vignette
    col *= 0.98 + 0.02 * sin(t * 50.0);                              // jemné mihání
    col += (hash(F + t) - 0.5) * 0.045;                              // zrno
    col = 1.0 - exp(-1.6 * col);                                     // tonemap

    O = vec4(col, 1.0);
}
