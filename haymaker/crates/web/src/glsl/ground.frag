// Wet ground: painted albedo, lit in place, with whatever stands on it
// mirrored in the water.
uniform sampler2DArray uGA, uGN;
uniform sampler2D uMirror, uShade;
uniform vec3 uKey, uAmb, uHaze, uRim;
uniform float uCam, uT, uRain, uTop, uWet, uFlash, uLen;
uniform vec2 uRes;
uniform int uN;
uniform vec4 uL[24];
uniform vec4 uC[24];
in vec2 vP;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oGlow;
vec2 rings(vec2 w) {
  vec2 o = vec2(0.);
  for (int k = 0; k < 2; k++) {
    vec2 g = vec2(22., 7.), q = w / g + float(k) * 13.7, c = floor(q);
    float h = hash(c + float(k)), t = fract(uT * (.9 + h * .5) + h * 7.);
    if (hash(c + floor(uT * (.9 + h * .5) + h * 7.)) > uRain * .55) continue;
    vec2 d = (fract(q) - .5) * vec2(1., .34) * 22.;
    float r = length(d * vec2(1., 2.6)), e = abs(r - t * 9.);
    if (e < 1.) o += normalize(d + .001) * (1. - t) * 2.4;
  }
  return o;
}
void main() {
  vec2 p = floor(vP);
  int wx = int(p.x + uCam);
  wx = ((wx % int(uLen)) + int(uLen)) % int(uLen);
  ivec3 at = ivec3(wx & 1023, int(p.y - uTop), wx >> 10);
  vec4 A = texelFetch(uGA, at, 0), N = texelFetch(uGN, at, 0);
  vec2 n2 = (N.rg * 255. - 128.) / 127.;
  vec3 n = normalize(vec3(n2.x, 1., n2.y * .8 + .1));
  float wet = A.a, z = p.y - uTop - 10., by = bayer(gl_FragCoord.xy);
  float sh = texture(uShade, vec2(p.x + .5, uRes.y - p.y - .5) / uRes).r;
  vec3 s = vec3(0.);
  for (int k = 0; k < uN; k++) {
    vec3 L = uL[k].xyz - vec3(p.x + uCam, 0., z);
    L.z *= 1.5;
    float d = length(L * vec3(1., .8, 1.)), a = max(0., 1. - d / (uL[k].w * 1.35));
    if (a <= 0.) continue;
    s += uC[k].rgb * a * a * max(0., dot(n, L / d) * .7 + .3) * (1. - sh * .62);
  }
  float lum = max(s.r, max(s.g, s.b));
  if (lum > .001) s *= floor(lum * 10. + .5 + (by - .5) * .5) / 10. / lum;
  float puddle = step(.97, wet);
  vec3 key = mix(uAmb, uKey, .55) * (1. - sh * .60) + uFlash * .5;
  vec3 c = A.rgb * (key + s * 1.55);
  c *= mix(1., .50, puddle);
  // Reflection.
  vec2 off = puddle * (rings(vec2(p.x + uCam, p.y)) + vec2(sin(p.y * 1.1 + uT * 2.6 + p.x * .03) * .7, 0.)) + (1. - puddle) * n2 * vec2(1.4, 2.6);
  // Open water: long swells that stretch whatever they mirror.
  if (uWet > .5) {
    float dd = 1. + z * .035, sw = sin(p.y * 1.7 / dd + uT * 2.1 + sin((p.x + uCam) * .021 + uT * .6) * 2.2);
    off = vec2(sw * (1.2 + z * .035), sin(p.y * .6 + uT * 1.3) * 1.5) + rings(vec2(p.x + uCam, p.y)) * .5;
  }
  vec2 uv = p + .5 + off;
  vec3 r = vec3(0.);
  #define M(dx, dy) texture(uMirror, vec2(uv.x + dx, uRes.y - uv.y - dy) / uRes).rgb
  if (puddle > .5) r = M(0., 0.);
  else r = (M(0., 0.) + M(.6, 3.) + M(-.6, -3.) + M(1.2, 7.) + M(-1.2, -6.)) * .2;
  float k = mix(smoothstep(.12, .8, wet) * .46, .80, puddle);
  c += r * k * (1. - sh * .25);
  if (uWet > .5) {
    float row = floor(z / (1.7 + z * .010)), wx2 = (p.x + uCam) * (.085 / (1. + z * .008)) + row * 5.1;
    float w = (sin(wx2 + uT * 1.4 + sin(uT * .8 + row) * 1.6) * .5 + .5) * noise(vec2((p.x + uCam) * .018 + uT * .35, row * 1.7));
    c = mix(c, c * .62, step(.5, fract(row * .5)) * .7);
    if (w > .46) c = mix(c, uRim, .22);
    if (w > .64) c = mix(c, vec3(.86, .94, 1.), .42);
  }
  float ringHi = (uWet > .5 ? 0. : 1.) * puddle * step(1.1, length(off));
  c += ringHi * (uRim * .30 + .05);
  c = mix(c, uHaze, .16 * (1. - clamp(z / 90., 0., 1.)));
  c *= mix(1., .72, smoothstep(96., 146., z));
  oCol = vec4(c, 1.);
  oGlow = vec4(r * k * .28, 1.);
}
