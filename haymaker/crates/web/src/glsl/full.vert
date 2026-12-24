layout(location=0) in vec2 aQ;
layout(location=1) in vec4 aR;
out vec2 vU;
#ifdef BACKDROP
const float Z = 1.;
#else
const float Z = 0.;
#endif
void main() { vU = mix(aR.xy, aR.zw, aQ); gl_Position = vec4(vU * 2. - 1., Z, 1.); }
