// The outline: a dark, tinted shell seen from behind.
in vec3 vW, vN, vQ, vH, vM;
flat in ivec3 vT;
uniform float uPalRow;
uniform vec4 uTint;     // colour, amount
uniform vec4 uGlow;     // coloured edge, amount
uniform float uFade;
layout(location=0) out vec4 oC;
void main() {
  if (uFade < 1. && noise3(vW * 26.) * .8 + .2 * hash(gl_FragCoord.xy) > uFade) discard;
  vec3 c = ramp(uPalRow, float(vT.x == 24 ? 1 : vT.x), 0.) * .42;
  c = mix(c, uTint.rgb, uTint.a);
  c = fog(c, vW);
  c = mix(c, uGlow.rgb, uGlow.a);
  oC = vec4(c, 1.);
}
