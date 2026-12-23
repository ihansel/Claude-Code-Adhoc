uniform vec3 uS0, uS1, uS2, uS3;
uniform float uT, uMoon, uStars, uCam, uFlash, uHorizon;
uniform int uKind; // 0 night, 1 storm, 2 none
uniform int uSea;
uniform vec3 uSeaCol, uRimC, uBeamC;
uniform vec4 uBeam; // origin x, y, angle, strength
uniform vec2 uMouse;
in vec2 vP;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oGlow;
vec3 grad(float t) {
  t = clamp(t, 0., 1.) * 3.;
  return t < 1. ? mix(uS0, uS1, t) : t < 2. ? mix(uS1, uS2, t - 1.) : mix(uS2, uS3, t - 2.);
}
void main() {
  vec2 p = floor(vP);
  float by = bayer(gl_FragCoord.xy);
  if (uKind == 2) { oCol = vec4(uS0, 1.); oGlow = vec4(0, 0, 0, 1); return; }
  float y = p.y / uHorizon;
  float q = floor(y * 22. + by) / 22.;
  vec3 c = grad(q);
  vec3 g = vec3(0.);
  // Clouds in three flat tones.
  float sp = uKind == 1 ? 14. : 3.;
  vec2 cp = vec2((p.x + uCam * .06 + uT * sp) * .0075, p.y * .026);
  float cl = fbm(cp + fbm(cp * 1.7 + uT * .02) * .8);
  float cover = uKind == 1 ? .36 : .52;
  float k = floor(smoothstep(cover, cover + .30, cl + (by - .5) * .05) * 4. + .3) / 4.;
  vec3 cc = uKind == 1 ? mix(uS1 * .8, uS3 * .9, clamp((cl - cover) * 1.6 + (1. - y) * .3, 0., 1.)) : mix(uS2, uS3, y * .8);
  if (uKind == 0) {
    vec2 sc = floor((p + vec2(uCam * .02, 0.)) / 3.);
    float s = hash(sc);
    if (s > .9965 - uStars * .004 && k < .2) { float tw = .6 + .4 * sin(uT * 3. + s * 900.); c += vec3(.8, .85, 1.) * tw * (1. - y); g += c * .4; }
    if (uMoon > 0.) {
      vec2 d = p - vec2(uMoon - uCam * .02, 46.);
      float r = length(d);
      float bands = floor(clamp(1. - r / 120., 0., 1.) * 7. + by) / 7.;
      c += vec3(.35, .4, .6) * bands * .5;
      if (r < 19.) { float cr = step(.62, noise(d * .16 + 5.)); c = mix(vec3(1., .97, .86), vec3(.80, .80, .78), cr * .8); g = c * .5; }
    }
  }
  c = mix(c, cc, k * (uKind == 1 ? .9 : .55));
  c += uFlash * vec3(.55, .62, .8) * (.35 + k);
  if (uSea == 1 && p.y > uHorizon) {
    float d = (p.y - uHorizon);
    float w = 0.;
    float row = floor(d / (1.5 + d * .05));
    float ph = (p.x + uCam * (.25 + d * .004)) * (.09 / (1. + d * .05)) + row * 7.3;
    w = sin(ph + uT * 1.6 + sin(uT * .7 + row) * 1.4) * .5 + .5;
    w *= noise(vec2(p.x * .02 + uT * .4 + uCam * .006, row));
    c = mix(uS2, uSeaCol, smoothstep(0., 40., d)) * .8;
    c = mix(c, uSeaCol * .45, step(.45, fract(row * .5)));
    if (w > .44) c = mix(c, uRimC, .35);
    if (w > .62) c = mix(c, vec3(.9, .96, 1.), .55);
    c += uFlash * .25;
  }
  if (uBeam.w > 0.) {
    vec2 d = p - uBeam.xy;
    float a = atan(d.y, d.x);
    float df = abs(mod(a - uBeam.z + 3.14159, 6.28318) - 3.14159);
    float b = max(0., 1. - df / .11) * smoothstep(760., 0., length(d)) + .35 * uBeam.w * max(0., 1. - length(d) / 60.);
    b = floor(b * 6. + by) / 6.;
    c += uBeamC * b * uBeam.w; g += uBeamC * b * uBeam.w * .4;
  }
  oCol = vec4(c, 1.);
  oGlow = vec4(g, 1.);
}
