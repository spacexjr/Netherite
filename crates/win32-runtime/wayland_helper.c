#include <wayland-client.h>
#include <stdio.h>

// zxdg_toplevel_decoration_v1 interface (manual definition)
static const struct wl_interface zxdg_toplevel_decoration_v1_interface = {
    .name = "zxdg_toplevel_decoration_v1",
    .version = 1,
    .method_count = 2,
    .methods = (struct wl_message[]){
        { .name = "destroy", .signature = "", .types = NULL },
        { .name = "set_mode", .signature = "u", .types = NULL },
    },
    .event_count = 1,
    .events = (struct wl_message[]){
        { .name = "configure", .signature = "u", .types = NULL },
    },
};

struct wl_shm_pool *wl_helper_create_pool(struct wl_shm *shm, int fd, int size) {
    return wl_shm_create_pool(shm, fd, size);
}

struct wl_buffer *wl_helper_create_buffer(struct wl_shm_pool *pool, int offset, int width, int height, int stride, int format) {
    return wl_shm_pool_create_buffer(pool, offset, width, height, stride, format);
}

void *wl_helper_get_toplevel_decoration(void *decor_manager, void *toplevel) {
    // zxdg_decoration_manager_v1.get_toplevel_decoration(new_id, toplevel)
    // Opcode 1 (0 is destroy).
    return wl_proxy_marshal_constructor((struct wl_proxy *)decor_manager, 1, &zxdg_toplevel_decoration_v1_interface, NULL, toplevel);
}

void wl_helper_set_decoration_mode(void *decoration, int mode) {
    // zxdg_toplevel_decoration_v1.set_mode(mode)
    wl_proxy_marshal((struct wl_proxy *)decoration, 1, mode);
}
