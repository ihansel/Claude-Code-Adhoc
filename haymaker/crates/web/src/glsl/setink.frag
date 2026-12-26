in vec3 vW, vN, vQ, vM;
flat in ivec3 vT;
flat in vec2 vR;
layout(location=0) out vec4 oC;
void main() { oC = vec4(vec3(.0060, .0052, .0090), .04 * step(vW.z, .58) * step(vW.y, 1.90)); }
