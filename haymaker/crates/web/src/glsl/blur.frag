uniform sampler2D uTex;
uniform vec2 uStep, uRes;
uniform float uKnee;
in vec2 vP;
layout(location=0) out vec4 oCol;
void main() {
  vec2 uv = vec2(vP.x, uRes.y - vP.y) / uRes;
  vec3 c = texture(uTex, uv).rgb * .227;
  c += (texture(uTex, uv + uStep * 1.385).rgb + texture(uTex, uv - uStep * 1.385).rgb) * .316;
  c += (texture(uTex, uv + uStep * 3.231).rgb + texture(uTex, uv - uStep * 3.231).rgb) * .0703;
  oCol = vec4(max(vec3(0.), c - uKnee), 1.);
}
