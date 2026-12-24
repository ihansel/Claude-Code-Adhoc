in vec3 vW, vN, vQ, vM;
flat in ivec3 vT;
flat in vec2 vR;
layout(location=0) out vec4 oC;
void main() { oC = vec4(fog(ramp(vR.x, float(vT.x), 0.) * .30, vW), 1.); }
