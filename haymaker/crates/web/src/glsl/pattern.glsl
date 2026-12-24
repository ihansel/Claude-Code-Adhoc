// Weaves, prints and masonry, worked out per pixel from the part's own frame.
// Returns height in metres in x; y shifts the shade, z swaps in the partner
// colour, w is free for gloss.
float hash1(float p) { return fract(sin(p * 127.1) * 43758.5453); }
vec4 pattern(int k, float s, vec3 q, vec3 n, float px) {
  vec4 o = vec4(0.);
  if (k == 0) return o;
  float fine = clamp(1.6 - px * 900., 0., 1.);
  if (k == 1 || k == 11) {
    float a = s / 128.;
    vec2 u = vec2(atan(q.z, q.x) * .16, q.y);
    float w = noise(u * vec2(9., 13.)), r = abs(noise(u * vec2(7., 24.) + w * 2.6) - .5) * 2.;
    o.x = (1. - r) * (1. - r) * .0052 * a * clamp(1.7 - px * 90., .25, 1.);
    o.y = (w - .5) * .22 * a;
    if (k == 11) {
      float t = sin((q.y * .8 + u.x * 2.) * 1300.) * fine;
      o.x += t * .00012; o.y += t * .05 + (noise(q.xy * 34.) - .5) * .34;
    }
    return o;
  }
  if (k == 2) { float a = atan(q.z, q.x) * floor(s * .24), r = sin(a), f = clamp(1.6 - px * 130., 0., 1.); o.x = r * .0022 * f; o.y = r * .30 * f; return o; }
  if (k == 3) {
    // Hair in locks a finger wide, with finer strands once there are pixels
    // enough to hold them.
    float a = atan(q.z, q.x), f = clamp(1.5 - px * 190., 0., 1.), f2 = clamp(1.6 - px * 420., 0., 1.);
    float r = noise(vec2(a * 5., q.y * 4.)), r2 = noise(vec2(a * 13., q.y * 6. + 3.)), r3 = noise(vec2(a * 34., q.y * 8.));
    float t = r * .6 + r2 * .4;
    o.x = (r * .004 + r2 * .0035 * f + r3 * .0014 * f2); o.y = (r - .5) * .7 + (r2 - .5) * .8 * f + (r3 - .5) * .5 * f2; o.w = t; return o;
  }
  if (k == 10) { float t = q.y / (s / 1000.) + .02 * noise(q.xz * 20.); o.z = smoothstep(-.03, .03, abs(fract(t) - .5) - .25); return o; }
  if (k == 12) {
    float p = s / 1000., a = atan(q.z, q.x) / PI, t = q.y / p + a * .55 + noise(q.xy * 14.) * .3, f = fract(t);
    float g = smoothstep(.0, .16, f) * smoothstep(1., .86, f);
    float near = clamp(1.8 - px * 230., 0., 1.); float ln = 1. - smoothstep(.0, 1., min(f, 1. - f) * p / max(px * 1.6, .0007)); o.y = (-2.6 * ln + (hash1(floor(t)) - .5) * .5) * near; return o;
  }
  if (k == 13) { float p = s / 1000., f = fract(q.y / p + .5), g = smoothstep(0., .22, f) * smoothstep(1., .78, f); o.x = g * .012; o.y = (g - .9) * .7; return o; }
  if (k == 14) { vec3 p = q / (s / 1000.); float a = noise3(p), b = noise3(p * 1.3 + 9.); o.z = smoothstep(.54, .58, a); o.y = -1.1 * smoothstep(.56, .60, b); return o; }
  if (k == 15) { vec2 u = vec2(atan(q.z, q.x) * .17, q.y) / (s / 1000.), f = abs(fract(u) - .5); o.z = (step(f.x, .20) + step(f.y, .20)) * .5; o.y = -(step(abs(f.x - .36), .035) + step(abs(f.y - .36), .035)) * .8; return o; }
  if (k == 16) {
    vec2 u = vec2(atan(q.z, q.x) * .17, q.y) / (s / 1000.), c = floor(u), f = fract(u) - .5 - (vec2(hash(c), hash(c + 7.)) - .5) * .4;
    float a = atan(f.y, f.x), r = length(f), e = .20 + .10 * cos(a * 5. + hash(c) * 6.);
    o.z = smoothstep(e + .03, e - .03, r); o.y = r < .07 ? -1.4 : 0.; return o;
  }
  if (k == 17) { float d = abs(atan(q.x, abs(q.z))) * .09; o.z = smoothstep(s / 1000. + .002, s / 1000. - .002, d); return o; }
  if (k == 18) { vec3 p = q / (s / 1000.); float a = noise3(p * 1.4), b = noise3(p * 2.9 + 4.); o.x = (a * .7 + b * .3) * .016; o.y = (a - .5) * 1.8 + (b - .5) * .9; return o; }
  if (k == 19) {
    // Ink: waves, a rope and a compass star around the arm.
    vec2 u = vec2(atan(q.z, q.x) * .06, q.y) / (s / 1000.);
    float w = abs(fract(u.y * 1.3 + .18 * sin(u.x * 9.)) - .5), a = smoothstep(.13, .10, w);
    vec2 f = vec2(fract(u.x + .5) - .5, fract(u.y * .42) - .5); f.y /= .42;
    float t = abs(f.x) * abs(f.y) * 40. + length(f) * 1.3;
    a = max(a * step(1.15, t), smoothstep(.95, .85, t));
    o.z = -a * smoothstep(-.02, .01, q.y) * smoothstep(.40, .36, q.y); return o;
  }
  // Masonry and carpentry lie on the face they are looked at from.
  vec3 an = abs(n);
  vec2 u = an.z > max(an.x, an.y) ? q.xy : an.x > an.y ? q.zy : q.xz;
  if (k == 4 || k == 5) {
    vec2 b = vec2(floor(s / 16.), mod(s, 16.)) * .04, g = u / b;
    float row = floor(g.y);
    if (k == 4) g.x += .5 * mod(row, 2.);
    vec2 c = floor(g), f = (fract(g) - .5) * b, h = b * .5;
    float id = hash(c + 3.7), m = k == 4 ? .0075 : .0050;
    float e = min(h.x - abs(f.x), h.y - abs(f.y));
    float d = smoothstep(0., m, e - .001 - .003 * noise(u * 40.));
    float sp = noise(u * 55.) * .6 + noise(u * 23. + id * 9.) * .4;
    o.x = d * (.0075 + .0035 * id) + sp * .0014 * d;
    o.y = (d - 1.) * 1.05 + (id - .5) * .95 * d + (sp - .5) * .35;
    o.w = d; return o;
  }
  if (k == 6) {
    float b = s / 100., g = u.x / b, c = floor(g), f = (fract(g) - .5) * b, e = b * .5 - abs(f);
    float d = smoothstep(0., .006, e), gr = noise(vec2(u.x * 60. + c * 9., u.y * 3.)) * .6 + noise(vec2(u.x * 170. + c * 7., u.y * 6.)) * .4;
    o.x = d * .006 + gr * .0016; o.y = (d - 1.) * 1.3 + (hash1(c + 2.) - .5) * .7 + (gr - .5) * .8; return o;
  }
  if (k == 7) {
    float b = s / 100., g = u.y / b, c = floor(g), f = fract(g);
    float d = smoothstep(0., .10, f), gr = noise(vec2(u.x * 3. + c * 5., u.y * 70.));
    o.x = (d * .6 + (1. - f) * .4) * .010; o.y = (d - 1.) * 1.2 + (f - .5) * .35 + (hash1(c + 5.) - .5) * .35 + (gr - .5) * .35; return o;
  }
  if (k == 8) { float b = s / 100., f = sin(u.x / b * 6.2832); o.x = f * .010; o.y = f * .28 + (noise(vec2(u.x * 4., u.y * 1.2)) - .5) * .7; return o; }
  if (k == 9) { float a = s / 64., r = noise(u * 9.) * .5 + noise(u * 27.) * .3 + noise(u * 70.) * .2; o.x = r * .010 * a; o.y = (r - .5) * 1.5 * a; return o; }
  return o;
}
