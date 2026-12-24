// The path of a fist: hot at the leading edge, torn into streaks behind.
in vec4 vC; in vec2 vU; in float vD;
uniform sampler2D uDepth;
uniform vec2 uRes;
uniform float uT;
layout(location=0) out vec4 oC;
void main() {
  float x = vU.x, y = vU.y;
  float s = noise(vec2(y * 13., x * 1.6 + 3.)) * .65 + noise(vec2(y * 31., x * 2.4)) * .35;
  float a = smoothstep(0., .22, y) * smoothstep(1., .93, y) * (1. - x) * smoothstep(x * 1.15 - .12, x * 1.15 + .10, s + .12 * y);
  float d = texture(uDepth, gl_FragCoord.xy / uRes).r * 2. - 1.; d = 270. / (91.5 - d * 88.5);
  a *= step(vD - .30, d);
  if (a <= .003) discard;
  float hot = smoothstep(.70, .97, y) * (1. - x);
  vec3 c = lin(vC.rgb) * (1. + 1.6 * hot) + hot * .9;
  a *= vC.a;
  oC = vec4(c * a, a * .35);
}
