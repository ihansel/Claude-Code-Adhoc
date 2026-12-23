layout(location=0) in vec2 q;
layout(location=1) in vec4 r; // x0 y0 x1 y1 in pixels
uniform vec2 uRes;
out vec2 vP;
void main() {
  vP = mix(r.xy, r.zw, q);
  gl_Position = vec4(vP / uRes * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
}
