#version 330 core
out vec4 FragColor;

uniform vec2 u_resolution;

void main() {
  vec2 st = gl_FragCoord.xy / u_resolution.xy;

  FragColor = vec4(st.x, st.y, 0.5, 1.0);
}
