// The path of a fist: hot at the leading edge, torn into streaks behind.
in vec4 vC; in vec2 vU; in float vD;
uniform sampler2D uDepth;
uniform vec2 uRes;
uniform float uT;
layout(location=0) out vec4 oC;
void main() {
  float x = vU.x, y = vU.y;
  // A dry brush pulled in an arc.
  float s = noise(vec2(y * 17., x * 1.1 + 3.)) * .6 + noise(vec2(y * 43., x * 1.7)) * .4;
  float w = fwidth(y) + .004, g = s - x * 1.05 + .10 * y;
  float a = smoothstep(.10, .10 + w, y) * smoothstep(1., 1. - w, y) * smoothstep(-.02, .02, g) * step(x, .97);
  float d = texture(uDepth, gl_FragCoord.xy / uRes).r * 2. - 1.; d = 270. / (91.5 - d * 88.5);
  a *= step(vD - .30, d);
  if (a <= .003) discard;
  vec3 c = mix(lin(vC.rgb), vec3(.92, .86, .72), smoothstep(-w, w, y - .62 - .30 * s) * step(x, .55));
  c = mix(c, vec3(.006, .005, .009), max(smoothstep(-w, w, y - .965), smoothstep(.05, .03, g) * .9));
  oC = vec4(c * a, a);
}
