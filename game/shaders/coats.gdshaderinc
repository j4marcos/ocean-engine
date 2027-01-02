// Phones and browsers add the sun in a pass of its own, and mix light and paint in another space than the PC does:
// the same surface came out far paler with it than in its light twin (FAR), and a square of brightness travelled with
// the wizard. So a lit material works out both coats itself, exactly as its twin does, and leaves to light() only the
// question whether something throws a shadow here: base is what stays in the shadow, sun what the sun adds to it.
varying vec3 c_base;
varying vec3 c_sun;
varying vec3 c_paint;
// c_base before the curve of the screen
varying vec3 c_deep;

vec3 unenc(vec3 c) { return pow((c + 0.055) / 1.055, vec3(2.4)); }
// dark_, full_: the finished colour without and with the sun. A macro, since only vertex() and fragment() themselves may
// write to a varying. What stays is handed over as a haze of one half (SHOW): the engine rounds dark tones off in every
// other way in, and halves the light for it, hence the 2 below.
#define LAY(p_, d_, f_, h_) c_deep = mix(lin(d_), h_.rgb, h_.a); c_base = enc(c_deep); c_sun = max(enc(mix(lin(f_), h_.rgb, h_.a)) - c_base, 0.0); c_paint = p_ * (1.0 - h_.a);
#define SHOW ALBEDO = vec3(1.0); EMISSION = vec3(0.0); FOG = vec4(c_deep * 2.0, 0.5);
// g_plain: no cast shadows, and then the engine puts the sun into the first pass
vec3 sun_coat(float at) { return 2.0 * (g_plain > 0.5 ? unenc(c_base + c_sun) - unenc(c_base) : unenc(c_sun * at)); }
vec3 lamp_coat(vec3 l) { return 2.0 * (unenc(c_base + c_paint * l) - unenc(c_base)); }
