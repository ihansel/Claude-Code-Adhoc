// The contour: ink from a brush, drawn as a shell seen from behind.
in vec3 vW, vN, vQ, vH, vM;
flat in ivec3 vT;
uniform float uPalRow;
uniform vec4 uTint;     // colour, amount
uniform vec4 uGlow;     // coloured edge, amount
uniform float uFade;
layout(location=0) out vec4 oC;
void main() {
  if (uFade < 1. && noise3(vW * 26.) * .8 + .2 * hash(gl_FragCoord.xy) > uFade) discard;
  // One ink for everyone. Only a warning is allowed to colour it.
  vec3 c = mix(vec3(.0060, .0052, .0090), uGlow.rgb, smoothstep(.30, .80, uGlow.a));
  oC = vec4(c, 1.);
}
