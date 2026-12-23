// The heart of the look. Every sprite pixel is a material, a normal and an ink
// flag; light picks a step on that material's colour ramp, so a neon sign can
// relight a character without ever leaving the palette.
uniform sampler2DArray uAtlas;
uniform sampler2D uPal;
uniform int uMode; // 0 lit, 1 mirror, 2 shadow, 3 dark foreground
uniform vec3 uKey, uKeyDir, uAmb, uRim, uRimDir, uHaze;
uniform float uHazeAmt, uLz, uGain;
uniform int uN;
uniform vec4 uL[24];
uniform vec4 uC[24];
in vec2 vUv;
flat in vec4 vA1, vA2, vA3, vA4, vA5;
flat in float vFx;
in vec3 vW;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oGlow;
vec3 ramp(int m, int i) { return texelFetch(uPal, ivec2(m * 8 + i, int(vA2.y)), 0).rgb; }
void main() {
  ivec2 uv = ivec2(min(floor(vUv), vA1.zw - 1.));
  vec4 t = texelFetch(uAtlas, ivec3(uv + ivec2(vA1.xy), int(vA2.x)), 0);
  if (t.a < .003) discard;
  float by = bayer(gl_FragCoord.xy);
  if (uMode == 2) { oCol = vec4(vA5.z); return; }
  if (vA3.w < by) discard;
  int b = int(t.r * 255. + .5), m = b & 31, line = b >> 5;
  vec3 n = vec3((t.gb * 255. - 128.) / 127., 0.);
  n.x *= vFx;
  n.z = sqrt(max(0., 1. - dot(n.xy, n.xy)));
  vec2 par = texelFetch(uPal, ivec2(m * 8 + 6, int(vA2.y)), 0).rg;
  float ao = mix(.5, 1., smoothstep(0., .8, t.a));
  float v = (dot(n, uKeyDir) * .5 + .5) * ao;
  int i = v < .30 ? 1 : v < .545 ? 2 : v < .835 ? 3 : 4;
  float sp = pow(max(0., dot(n, normalize(uKeyDir + vec3(0, 0, 1)))), 26.) * par.x;
  if (sp > .27) i = 5;
  if (line == 1) i = i > 3 ? 1 : 0;
  else if (line == 2) i = 0;
  else if (line == 3) i = max(i - 1, 1);
  vec3 c = ramp(m, i), base = ramp(m, clamp(i, 2, 4));
  vec3 lit = i >= 3 ? uKey : mix(uAmb, uKey, float(i) * .25);
  // Local lights, stepped and dithered onto the ramp.
  vec3 s = vec3(0.);
  float gl = 0.;
  for (int k = 0; k < uN; k++) {
    vec3 L = uL[k].xyz + vec3(0., 0., uLz) - vW;
    float d = length(L), a = max(0., 1. - d / uL[k].w);
    if (a <= 0.) continue;
    L /= d + .001;
    float nd = max(0., dot(n, L) * .82 + .18);
    s += uC[k].rgb * a * a * nd * ao;
    gl += pow(max(0., dot(n, normalize(L + vec3(0, 0, 1)))), 20.) * par.x * a;
  }
  float lum = max(s.r, max(s.g, s.b));
  if (lum > .001) s *= min(floor(lum * 8. + .5 + (by - .5) * .34) / 8., 1.55) / lum;
  float ink = line == 1 || line == 2 ? .22 : 1.;
  c = c * mix(lit, vec3(1.3), par.y) + base * s * 1.25 * ink * (1. - par.y);
  if (gl > .34 && line == 0) c += s * .5 + .06;
  // Rim from the sky behind.
  bool face = m == 2 || m == 4 || m == 5;
  if (ink == 1. && !face) c += uRim * smoothstep(.50, .62, dot(n, uRimDir) * (1.25 - n.z * .6)) * (m == 1 ? .34 : .5) * (1. - par.y);
  if (uMode == 3) c = mix(c * .16, uHaze * .10, .5) + uRim * .10 * smoothstep(.55, .7, dot(n, uRimDir));
  c = mix(c, uHaze, uHazeAmt * (1. - par.y));
  c = mix(c, vec3(1.), vA3.z) + vA4.rgb;
  c *= uGain;
  float g = par.y * (line == 2 ? 0. : 1.) + vA5.w;
  if (uMode == 1) { oCol = vec4(c * (1. + g * .7), 1.); return; }
  oCol = vec4(c, 1.);
  oGlow = vec4(c * g + vA4.rgb * .6 + vA3.z * .35, 1.);
}
