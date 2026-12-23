// A repeating skyline strip, faded into the haze by distance.
uniform sampler2D uTex;
uniform vec3 uHaze;
uniform float uScroll, uFade, uTop, uFlash;
in vec2 vP;
layout(location=0) out vec4 oCol;
layout(location=1) out vec4 oGlow;
void main() {
  ivec2 p = ivec2(int(floor(vP.x + uScroll)) & 1023, int(vP.y - uTop));
  vec4 t = texelFetch(uTex, p, 0);
  if (t.a < .1) discard;
  float lit = t.a < .9 ? 1. : 0.;
  float f = uFade * (.45 + .55 * float(p.y) / 220.);
  vec3 c = mix(t.rgb, uHaze, floor(f * 8. + bayer(gl_FragCoord.xy)) / 8. * (1. - lit * .75));
  c += uFlash * .22;
  oCol = vec4(c, 1.);
  oGlow = vec4(c * lit * .8, 1.);
}
