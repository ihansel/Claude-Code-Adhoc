// The contour: ink from a brush, drawn as a shell seen from behind.
in vec3 vW, vN, vQ, vH, vM;
flat in ivec3 vT;
uniform float uPalRow;
uniform vec4 uTint;     // colour, amount
uniform vec4 uGlow;     // coloured edge, amount
uniform float uFade, uLine, uHalo;
layout(location=0) out vec4 oC;
uniform float uPool;
void main() {
  if (vW.y < uPool) discard;
  if (uFade < 1. && noise3(vW * 26.) * .8 + .2 * hash(gl_FragCoord.xy) > uFade) discard;
  // One ink for everyone. Only a warning is allowed to colour it, and only
  // round the outside: with their inner lines red a person is a red blot.
  vec3 c = mix(vec3(.0060, .0052, .0090), uGlow.rgb, smoothstep(.30, .80, uGlow.a) * (uLine < .5 ? .22 : 1.));
  if (uLine > .5 && uLine < 1.5) c = mix(mix(uRim * .85 + .05, uGlow.rgb, smoothstep(.1, .5, uGlow.a)), uTint.rgb * .012, uTint.a);
  // Paper, whatever the lamps are doing.
  if (uLine > .5 && uLine < 1.5) c = mix(c, vec3(.90, .82, .64), min(uHalo * 1.4, 1.) * (1. - uTint.a) * (1. - smoothstep(.1, .5, uGlow.a)));
  oC = vec4(c, 1.);
}
