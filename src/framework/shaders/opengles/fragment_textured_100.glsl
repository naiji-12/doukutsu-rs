#version 100

precision mediump float;

uniform sampler2D Texture;
uniform float Saturation;
varying vec2 Frag_UV;
varying vec4 Frag_Color;

void main()
{
    vec4 texel = texture2D(Texture, Frag_UV.st);
    float luma = dot(texel.rgb, vec3(0.2126, 0.7152, 0.0722));
    vec3 color = mix(vec3(luma), texel.rgb, Saturation);
    gl_FragColor = Frag_Color * vec4(color, texel.a);
}
