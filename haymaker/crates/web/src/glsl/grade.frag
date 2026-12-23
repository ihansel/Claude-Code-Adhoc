uniform sampler2D uScene, uBloomA, uBloomB;
uniform vec2 uRes, uKick;
uniform vec3 uHaze, uTint, uFade;
uniform float uSat, uCon, uFlash, uDanger, uFadeAmt, uFocus, uGrey;
in vec2 vP;
layout(location=0) out vec4 oCol;
void main() {
  vec2 uv = vec2(vP.x, uRes.y - vP.y) / uRes;
  vec3 c = texture(uScene, uv).rgb;
  if (uKick.x + uKick.y > 0.) {
    vec2 d = (uv - .5) * uKick.x * .012;
    c = vec3(texture(uScene, uv + d).r, c.g, texture(uScene, uv - d).b);
  }
  vec3 b = texture(uBloomA, uv).rgb * .75 + texture(uBloomB, uv).rgb * .95;
  c = c + b * (1. - c * .45);
  float l = dot(c, vec3(.3, .55, .15));
  c = mix(vec3(l), c, uSat * (1. - uGrey));
  c = (c - .42) * uCon + .42;
  c = mix(c, c * c * (3. - 2. * c), .22);
  vec2 q = uv - .5;
  float vig = smoothstep(.86, .32, length(q * vec2(1., .92)));
  c *= mix(.62, 1., vig);
  c += uHaze * .025;
  c = mix(c, vec3(1., .10, .06), uDanger * smoothstep(.30, .72, length(q)) * .55);
  c = mix(c, vec3(1.), uFlash);
  c *= uTint;
  c = mix(c, uFade, uFadeAmt);
  oCol = vec4(c, 1.);
}
