// Everything too far away to be a thing: air, cloud, stars, sea, the beam.
in vec2 vU;
uniform vec3 uS0, uS1, uS2, uS3, uSeaCol, uRimC, uHaze;
uniform vec4 uBeam;      // origin x, y (page), angle, strength
uniform vec3 uMoon;      // where, and how big
uniform float uT, uAspect, uStars, uCam, uFlash;
uniform int uKind, uSea;
layout(location=0) out vec4 oC;
vec3 grad(float t) { t = clamp(t, 0., 1.) * 3.; return t < 1. ? mix(uS0, uS1, t) : t < 2. ? mix(uS1, uS2, t - 1.) : mix(uS2, uS3, t - 2.); }
void main() {
  vec2 p = vec2(vU.x * 640., (1. - vU.y) * 360.);
  if (uKind == 2) { float n = fbm(p * .006 + uCam * .02); oC = vec4(vec3(.0), 0.); return; }
  float hz = uSea == 1 ? 142. : 214., y = p.y / hz;
  vec3 c = grad(y);
  bool storm = uKind == 1;
  float sp = storm ? 15. : 3.;
  vec2 cp = vec2((p.x + uCam * 5. + uT * sp) * .0062, p.y * .021 + 2.);
  float w = fbm(cp * 1.5 + uT * .012), cl = fbm(cp + vec2(w * .9, w * .5)), lo = fbm(cp + vec2(w * .9, w * .5) + vec2(.05, .09));
  float cover = storm ? .30 : .50, k = smoothstep(cover, cover + .32, cl), under = clamp((lo - cl) * 5. + .5, 0., 1.);
  vec3 cc = storm ? mix(uS1 * .55, uS3 * 1.1, clamp((cl - cover) * 1.3 + under * .35 + (1. - y) * .1, 0., 1.)) : mix(uS1 * 1.1, uS3 * 1.15, clamp(y * .7 + under * .4, 0., 1.));
#ifdef PLAIN
  // On a page of ink nobody sees this: there the moon is a hole in the wash,
  // and it is cut out below.
  if (!storm) {
    vec2 q = (p + vec2(uCam * .4, 0.)) * .42, i = floor(q); float h = hash(i);
    if (uKind != 3 && h > .985 - uStars * .02) { float d = length(fract(q) - .5 - (vec2(hash(i + 3.), hash(i + 8.)) - .5) * .6); c += vec3(.75, .85, 1.) * smoothstep(.20 * hash(i + 5.) + .05, .0, d) * (.6 + .5 * sin(uT * 2. + h * 900.)) * (1. - y) * (1. - k) * 2.; }
    if (uMoon.x > 0.) {
      vec2 d = p - uMoon.xy; float r = length(d) * 21. / uMoon.z;
      c += vec3(.30, .38, .60) * (exp(-r * .020) * .55 + exp(-r * .07) * .7);
      float m = smoothstep(21., 20., r); vec3 mc = vec3(1.25, 1.2, 1.05) * (1. - .38 * smoothstep(.45, .65, fbm(d * .075 + 5.))) * (1. - .25 * r / 21.);
      c = mix(c, mc * 1.5, m); cc += vec3(.35, .40, .55) * exp(-r * .022) * .8;
    }
  }
#endif
  c = mix(c, cc, k * (storm ? .94 : .72));
  c += uFlash * vec3(.55, .65, .95) * (.30 + 1.3 * k * smoothstep(0., 1., fbm(cp * 2. + 4.)));
  if (uSea == 1 && p.y > hz) {
    float d = p.y - hz, per = 1. / (d * .022 + .05), x = (p.x - 320.) * per * .10 + uCam * .35, z = per * 9.;
    float a = 0., am = 1., tot = 0.; vec2 q = vec2(x, z);
    for (int i = 0; i < 5; i++) { float n = sin(q.x * 1.1 + q.y * 2.3 + uT * (1. + .3 * float(i)) + noise(q * .7 + float(i)) * 4.); a += (1. - abs(n)) * am; tot += am; am *= .55; q = q * 1.9 + vec2(3.1, 1.7) + uT * .12; }
    a /= tot;
    float f = smoothstep(0., 70., d);
    vec3 s = mix(uS2 * .8 + uHaze * .3, uSeaCol * .7, f); s = mix(s * .45, s * 1.5, smoothstep(.30, .72, a));
    s += (uRimC * .5 + .15) * smoothstep(.66, .80, a) * (.25 + .75 * f);
    s = mix(s, vec3(.85, .92, 1.), smoothstep(.76, .90, a + .10 * noise(q * 3.)) * f * .8);
    c = mix(c, s, smoothstep(0., 2.5, d)); c += uFlash * vec3(.4, .5, .7) * a * .8;
  }
  float beam = 0.;
  if (uBeam.w > 0.) {
    vec2 d = p - uBeam.xy; float a = atan(d.y, d.x), df = abs(mod(a - uBeam.z + 3.14159, 6.28318) - 3.14159), r = length(d);
    float b = exp(-df * df * 260.) * smoothstep(900., 0., r) * (.8 + .5 * noise(d * .02 + uT * .4)) + .8 * exp(-r * .06);
    c += vec3(1., .88, .58) * b * uBeam.w * 1.3;
    beam = step(df, .062 + (noise(vec2(r * .02, a * 90.)) - .5) * .006) * step(r, 1400.);
  }
#ifdef PLAIN
  oC = vec4(c, 0.); return;
#endif
  float dry = noise(p * vec2(.05, .55)) - .5, warm = smoothstep(.10, .30, (uS3.r - uS3.b) / max(uS3.r, .01)) * step(.62, y + dry * .16);
  float t = .15 + .08 * floor(clamp(y + dry * .20, 0., .99) * 3.) + warm * .22;
  t += step(.5, k + dry * .35) * (storm ? .10 : -.07) + step(.5, k) * step(.62, under + dry * .3) * .09;
  if (uKind == 3) {
    // By day the air is as light as its own four colours, laid on in a few flat
    // washes; clouds are paper, with a wash along the foot of them.
    vec3 g = grad((floor(clamp(y + dry * .20, 0., .99) * 5.) + .5) / 5.);
    t = pow(lum(g), .4545); warm = smoothstep(.10, .30, (g.r - g.b) / max(g.r, .01));
    t += step(.5, k + dry * .35) * .12 - step(.5, k) * step(.62, under + dry * .3) * .20;
  }
  if (uMoon.x > 0.) t = mix(t, .92, smoothstep(.3, -.3, length(p - uMoon.xy) - uMoon.z + .7));
  if (uSea == 1 && p.y > hz) {
    t = lum(c) < .035 ? .12 : lum(c) < .16 ? .30 : .80;
    // Close under the horizon the waves are finer than the print: long strokes of the brush.
    float g = noise(vec2((p.x + uCam * 5.) * .016 + uT * .05, p.y * .42)) * .7 + noise(vec2(p.x * .07 - uT * .2, p.y * .9)) * .3;
    if (p.y < hz + 30.) t = g > .66 && p.y > hz + 3. ? .62 : g > .44 ? .26 : .12;
  }
  float bl = beam * .30;
  t = min(.95, t + bl + uFlash * .4);
  oC = vec4(pow(t, 2.2) * mix(vec3(1.), vec3(1.28, .97, .55), max(warm, step(.01, bl))), 0.);
}

