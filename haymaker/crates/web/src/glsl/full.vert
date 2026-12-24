layout(location=0) in vec2 aQ;
layout(location=1) in vec4 aR;
out vec2 vU;
void main() { vU = mix(aR.xy, aR.zw, aQ); gl_Position = vec4(vU * 2. - 1., 0., 1.); }
