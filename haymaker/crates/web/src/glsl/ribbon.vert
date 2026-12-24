layout(location=0) in vec3 aP;
layout(location=1) in vec4 aC;
layout(location=2) in vec2 aU;
uniform mat4 uVP;
out vec4 vC; out vec2 vU; out float vD;
void main() { gl_Position = uVP * vec4(aP, 1.); vC = aC; vU = aU; vD = gl_Position.w; }
