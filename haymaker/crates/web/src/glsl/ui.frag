uniform sampler2D uFont;
in vec2 vUv; in float vT;
flat in vec4 vA, vB, vR;
layout(location=0) out vec4 oCol;
void main() {
  float a = vA.a;
  if (vR.z >= 0.) a *= texelFetch(uFont, ivec2(vUv), 0).a;
  if (a <= .002) discard;
  oCol = vec4(mix(vA.rgb, vB.rgb, vT) * a, a);
}
