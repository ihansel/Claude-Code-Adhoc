// Light, shared by everything solid.
uniform sampler2D uPal;
uniform sampler2DShadow uShadow;
uniform mat4 uShadowM;
uniform vec3 uEye, uKey, uKeyDir, uSky, uGround, uRim, uRimDir, uHaze, uWash;   // uWash: what the shadows of this page are printed in
uniform vec4 uFog;      // start, reach, most, floor mist
uniform float uT, uFlash;
uniform int uN;
uniform vec4 uL[16];    // where, reach
uniform vec4 uC[16];    // colour, how directional downwards (cone)
vec3 ramp(float row, float mat, float s) {
  s = clamp(s, 0., 5.);
  int x = int(mat + .5) * 8, y = int(row + .5), a = int(s), b = min(a + 1, 5);
  return lin(mix(texelFetch(uPal, ivec2(x + a, y), 0).rgb, texelFetch(uPal, ivec2(x + b, y), 0).rgb, s - float(a)));
}
vec2 params(float row, float mat) { return texelFetch(uPal, ivec2(int(mat + .5) * 8 + 6, int(row + .5)), 0).rg; }
float shadowAt(vec3 w, vec3 n) {
  vec4 q = uShadowM * vec4(w + n * .018, 1.);
  vec3 s = q.xyz * .5 + .5;
  if (s.x < .002 || s.x > .998 || s.y < .002 || s.y > .998 || s.z > .999) return 1.;
  s.z -= .0012;
  vec2 e = 1.15 / vec2(textureSize(uShadow, 0));
  float a = hash(gl_FragCoord.xy) * 6.283, k = 0.;
  vec2 r = vec2(cos(a), sin(a));
  k += texture(uShadow, vec3(s.xy + e * r * 1.2, s.z));
  k += texture(uShadow, vec3(s.xy - e * r * 1.2, s.z));
  k += texture(uShadow, vec3(s.xy + e * vec2(-r.y, r.x) * .8, s.z));
  k += texture(uShadow, vec3(s.xy - e * vec2(-r.y, r.x) * .8, s.z));
  return k * .25;
}
// The same with a steady kernel, for shading that is cut to a hard edge.
float shadowFlat(vec3 w, vec3 n) {
  vec4 q = uShadowM * vec4(w + n * .024, 1.);
  vec3 s = q.xyz * .5 + .5;
  if (s.x < .002 || s.x > .998 || s.y < .002 || s.y > .998 || s.z > .999) return 1.;
  s.z -= .0016;
  vec2 e = 1.3 / vec2(textureSize(uShadow, 0));
  float k = texture(uShadow, s) * 2.;
  k += texture(uShadow, vec3(s.xy + e, s.z)) + texture(uShadow, vec3(s.xy - e, s.z));
  k += texture(uShadow, vec3(s.xy + vec2(e.x, -e.y), s.z)) + texture(uShadow, vec3(s.xy - vec2(e.x, -e.y), s.z));
  return k / 6.;
}
vec3 fog(vec3 c, vec3 w) {
  float d = (uFog.x - w.z) / uFog.y;
  float k = (1. - exp(-max(0., d))) * uFog.z;
  float m = uFog.w * exp(-max(0., w.y) * 1.5) * clamp(.35 - w.z * .25, 0., 1.);
  return mix(c, uHaze, clamp(k + m, 0., .92));
}
// Screen-space bump from a height in metres.
vec3 bump(vec3 n, vec3 w, float h) {
  vec3 dx = dFdx(w), dy = dFdy(w);
  float hx = dFdx(h), hy = dFdy(h);
  vec3 r1 = cross(dy, n), r2 = cross(n, dx);
  float det = dot(dx, r1);
  vec3 g = sign(det) * (hx * r1 + hy * r2);
  return normalize(abs(det) * n - g);
}

// The page. Scenery only decides a VALUE; grade.frag lays the washes.
uniform vec3 uSpot;
const float T[4] = float[4](0., .27, .46, .86);     // ink, dark wash, wash, paper
float tv(float v) { return T[int(clamp(v, 0., 3.) + .5)]; }
vec3 value(float t, float warm) { return pow(max(t, 0.), 2.2) * mix(vec3(1.), vec3(1.28, .97, .55), warm); }
