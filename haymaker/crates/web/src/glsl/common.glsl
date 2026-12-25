#define PI 3.14159265
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float hash3(vec3 p) { p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yzx + 33.33); return fract((p.x + p.y) * p.z); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
float noise3(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  vec2 e = vec2(0, 1);
  return mix(mix(mix(hash3(i), hash3(i + e.yxx), f.x), mix(hash3(i + e.xyx), hash3(i + e.yyx), f.x), f.y),
             mix(mix(hash3(i + e.xxy), hash3(i + e.yxy), f.x), mix(hash3(i + e.xyy), hash3(i + e.yyy), f.x), f.y), f.z);
}
float fbm(vec2 p) { return noise(p) * .5 + noise(p * 2.03 + 7.1) * .27 + noise(p * 4.1 + 3.3) * .15 + noise(p * 8.3) * .08; }
vec3 lin(vec3 c) { return c * (c * (c * .305306011 + .682171111) + .012522878); }
// How many pixels inside a panel a point of the page lies. The panel is a
// middle and half a size; `skew` is how much further its left and right sides
// lean at the top, and its top and foot climb at the right.
float pane(vec2 u, vec4 at, vec4 skew, vec2 px) {
  vec2 p = (u - at.xy) / px, h = at.zw / px, t = p / (2. * h); vec4 k = skew / px.xxyy, l = k / (2. * h.yyxx);
  vec4 d = vec4(p.x + h.x - k.x * t.y, h.x - p.x + k.y * t.y, h.y - p.y + k.z * t.x, p.y + h.y - k.w * t.x) / sqrt(1. + l * l);
  return min(min(d.x, d.y), min(d.z, d.w)) * px.y * 1080.;
}
// How far inside the light of the great lamp a point of the page lies, 0 or 1.
// `r` is the lamp, its way and half its spread; `k` starts with its reach.
float ray(vec2 p, vec4 r, vec4 k) {
  vec2 d = p - r.xy; float l = length(d), a = mod(atan(d.y, d.x) - r.z + PI, 2. * PI) - PI;
  float tear = (noise(vec2(l * .035, step(0., a) * 7.)) - .5) * (2. + l * .012) + (noise(vec2(l * .22, 3. + step(0., a) * 7.)) - .5) * 1.3;
  float e = min((r.w - abs(a)) * max(l, 1.) + tear * step(r.w, 3.1), k.x + (noise(vec2(a * 40., 5.)) - .5) * min(60., k.x * .16) - l);
  return max(smoothstep(-.35, .35, e), smoothstep(.5, -.5, l - 7.)) * step(1e-5, r.w);
}
float lum(vec3 c) { return dot(c, vec3(.2126, .7152, .0722)); }
