// Sharp-edged upscale, with an optional tube to look at it through.
uniform sampler2D uTex;
uniform vec2 uSrc, uOut;
uniform float uCrt;
in vec2 vP;
layout(location=0) out vec4 oCol;
void main() {
  vec2 uv = vP / uOut;
  if (uCrt > 0.) { vec2 q = uv * 2. - 1.; q *= 1. + dot(q.yx, q.yx) * vec2(.012, .018) * uCrt; uv = q * .5 + .5; if (uv.x < 0. || uv.y < 0. || uv.x > 1. || uv.y > 1.) { oCol = vec4(0, 0, 0, 1); return; } }
  vec2 t = vec2(uv.x, 1. - uv.y) * uSrc, sc = max(floor(uOut / uSrc), vec2(1.));
  vec2 f = fract(t), e = .5 - .5 / sc, d = (f - .5);
  vec2 g = (d - clamp(d, -e, e)) * sc + .5;
  vec3 c = texture(uTex, (floor(t) + g) / uSrc).rgb;
  if (uCrt > 0.) {
    float y = fract(t.y);
    float lum = dot(c, vec3(.33));
    float beam = mix(.62, .92, lum);
    float s = 1. - pow(abs(y - .5) * 2., 2.) * (1. - beam) * 1.3;
    c *= mix(1., s * 1.14, uCrt);
    float m = mod(vP.x, 3.);
    c *= mix(vec3(1.), vec3(m < 1. ? 1.10 : .95, m >= 1. && m < 2. ? 1.08 : .95, m >= 2. ? 1.10 : .95), uCrt);
  }
  oCol = vec4(c, 1.);
}
