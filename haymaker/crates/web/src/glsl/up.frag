in vec2 vU;
uniform sampler2D uTex;
uniform vec2 uStep;
uniform float uGain;
layout(location=0) out vec4 oC;
void main() {
  vec3 c = vec3(0.);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) c += texture(uTex, vU + uStep * vec2(x, y)).rgb * (x == 0 ? 2. : 1.) * (y == 0 ? 2. : 1.);
  oC = vec4(c / 16. * uGain, 0.);
}
