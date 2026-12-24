// Bloom going down: a wide, stable filter; the first step keeps only what glows.
in vec2 vU;
uniform sampler2D uTex;
uniform vec2 uStep;
uniform float uKnee;
layout(location=0) out vec4 oC;
vec3 t(float x, float y) { return texture(uTex, vU + uStep * vec2(x, y)).rgb; }
void main() {
  vec3 a = t(-1., -1.) + t(1., -1.) + t(-1., 1.) + t(1., 1.);
  vec3 c = a * .125 + (t(-2., 0.) + t(2., 0.) + t(0., -2.) + t(0., 2.)) * .0625 + (t(-2., -2.) + t(2., -2.) + t(-2., 2.) + t(2., 2.)) * .03125 + t(0., 0.) * .125;
  if (uKnee > 0.) { float l = max(c.r, max(c.g, c.b)); c *= smoothstep(uKnee * .72, uKnee * 1.9, l); c = min(c, vec3(9.)); }
  oC = vec4(c, 1.);
}
