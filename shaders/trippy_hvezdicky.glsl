// Trippy glitch shader + hvězdičkový glitch – Shadertoy (Image tab)
// Vrstvy: 1) warp plazma  2) RGB split + posun řádků  3) HVĚZDY (bílá/šedá/modrá/žlutá)
//         4) scanlines + inverzní bloky  5) vignette + zrno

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

vec3 pal(float t){
    return 0.5 + 0.5 * cos(6.28318 * (t + vec3(0.0, 0.33, 0.67)));
}

// VRSTVA 1: domain-warped plazma s kroužky
vec3 plasma(vec2 uv, float t){
    vec2 q = vec2(fbm(uv * 2.0 + t * 0.2),
                  fbm(uv * 2.0 + vec2(5.2, 1.3) - t * 0.15));
    vec2 r = vec2(fbm(uv * 2.0 + 4.0 * q + vec2(1.7, 9.2) + t * 0.3),
                  fbm(uv * 2.0 + 4.0 * q + vec2(8.3, 2.8) - t * 0.25));
    float f = fbm(uv * 2.0 + 4.0 * r);
    float rings = sin(length(uv) * 12.0 - t * 2.0 + f * 10.0);
    return pal(f * 1.5 + r.x + t * 0.1 + 0.15 * rings);
}

// tvar jedné hvězdy: jasné jádro + 4 paprsky (kříž)
float starShape(vec2 d){
    float r = length(d);
    float core = exp(-r * r * 500.0);
    float rays = exp(-abs(d.x) * 90.0) * smoothstep(0.45, 0.0, abs(d.y))
               + exp(-abs(d.y) * 90.0) * smoothstep(0.45, 0.0, abs(d.x));
    return core * 1.5 + rays * 0.6;
}

// VRSTVA 3: hvězdy ve 3 hloubkách, glitch = trhání + RGB rozjetí
vec3 stars(vec2 uv, float t, float g){
    vec3 acc = vec3(0.0);
    for (int l = 0; l < 3; l++){
        float fl = float(l);
        float sc = 5.0 + fl * 4.5;                       // hustota hvězd
        vec2 p = uv * sc + vec2(0.0, t * (0.12 + 0.08 * fl)); // pomalý pád
        vec2 id = floor(p);
        vec2 f = fract(p) - 0.5;

        float h = hash(id + fl * 31.7);
        if (h < 0.55) continue;                          // ne každá buňka má hvězdu

        vec2 off = (vec2(hash(id + 7.1), hash(id + 3.3)) - 0.5) * 0.6;
        vec2 d = f - off;

        // glitch: horizontální trhnutí hvězdy + rozjetí kanálů
        float tear = step(0.88, hash(vec2(id.y, floor(t * 10.0) + fl))) * (0.2 + g);
        d.x += (hash(vec2(id.y, t)) - 0.5) * 0.5 * tear;
        float ab = 0.015 + 0.06 * g * tear;

        float tw = 0.5 + 0.5 * sin(t * (2.0 + h * 5.0) + h * 40.0); // blikání

        // barva: bílá / světle šedá / výrazná světle modrá / lehce žlutá
        float c = hash(id + 11.9);
        vec3 sc3 = c < 0.40 ? vec3(1.0)
                 : c < 0.65 ? vec3(0.75, 0.77, 0.80)
                 : c < 0.90 ? vec3(0.45, 0.80, 1.0)
                 :            vec3(1.0, 0.90, 0.45);

        vec3 s = vec3(starShape(d + vec2(ab, 0.0)),
                      starShape(d),
                      starShape(d - vec2(ab, 0.0)));
        acc += s * sc3 * tw * (1.0 - 0.25 * fl);         // vzdálenější = slabší
    }
    return acc;
}

void mainImage(out vec4 O, in vec2 F){
    vec2 R = iResolution.xy;
    vec2 uv = (F - 0.5 * R) / R.y;
    float t = iTime;

    float g = step(0.85, hash(vec2(floor(t * 6.0), 1.0)));

    // VRSTVA 2a: posun pásů
    float row = floor(F.y / (R.y / 24.0));
    float blk = hash(vec2(row, floor(t * 8.0)));
    float shift = (blk > 0.8 ? (blk - 0.9) * 0.8 : 0.0) * (0.3 + g);
    uv.x += shift;

    // VRSTVA 2b: RGB split
    float ab = 0.01 + 0.05 * g + 0.01 * sin(t * 3.0);
    vec3 col;
    col.r = plasma(uv + vec2(ab, 0.0), t).r;
    col.g = plasma(uv, t).g;
    col.b = plasma(uv - vec2(ab, 0.0), t).b;

    // plazmu lehce ztmavíme, ať hvězdy vyniknou
    col *= 0.75;

    // VRSTVA 3: hvězdy (přičítají se světlem)
    col += stars(uv, t, g);

    // VRSTVA 4: scanlines + inverzní bloky
    col *= 0.85 + 0.15 * sin(F.y * 1.5 + t * 20.0);
    vec2 b = floor(F / (R / vec2(12.0, 8.0)));
    float bh = hash(b + floor(t * 5.0));
    if (bh > 0.96) col = 1.0 - col.gbr;

    // VRSTVA 5: vignette + zrno + kontrast
    col *= 1.0 - 0.6 * dot(uv, uv);
    col += (hash(F + t) - 0.5) * 0.08;
    col = smoothstep(0.0, 1.0, col);

    O = vec4(col, 1.0);
}
