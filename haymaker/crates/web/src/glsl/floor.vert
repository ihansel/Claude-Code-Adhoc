layout(location=0) in vec2 aQ;
layout(location=1) in vec4 aR;   // x0, z0, x1, z1
uniform mat4 uVP;
out vec3 vW;
void main() { vec2 p = mix(aR.xy, aR.zw, aQ); vW = vec3(p.x, 0., p.y); gl_Position = uVP * vec4(vW, 1.); }
