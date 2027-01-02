shader_type spatial;
#ifdef SOLID
render_mode unshaded, cull_back, skip_vertex_transform;
#else
render_mode ambient_light_disabled, specular_disabled, cull_back, skip_vertex_transform;
#endif
stencil_mode write, compare_always, 1;
#include "common.gdshaderinc"
#if defined(PHONE) && !defined(SOLID)
#include "coats.gdshaderinc"
#endif

#define CAP
#include "terrain.gdshaderinc"
