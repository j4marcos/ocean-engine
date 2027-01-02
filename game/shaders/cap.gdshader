shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_back, skip_vertex_transform;
stencil_mode write, compare_always, 1;
#include "common.gdshaderinc"
#ifdef PHONE
#include "coats.gdshaderinc"
#endif

#define CAP
#include "terrain.gdshaderinc"
