#pragma once
#include <stdint.h>
#ifdef __cplusplus
#define CC_NOEXCEPT noexcept
extern "C" {
#else
#define CC_NOEXCEPT
#endif
typedef struct CcPetState { int32_t x,y,drag; double dpi; } CcPetState;
typedef struct CcBakeStatus { int32_t state,total,done,coat; double scale; } CcBakeStatus;
int32_t cc_pet_new(void** out) CC_NOEXCEPT;
void cc_pet_free(void* ctx) CC_NOEXCEPT;
int32_t cc_pet_init(void* ctx,void* cat_hwnd,void* yarn_hwnd) CC_NOEXCEPT;
int32_t cc_pet_config(void* ctx,int32_t coat,int32_t size,int32_t opacity,int32_t shapes,int32_t sounds,int32_t baked) CC_NOEXCEPT;
int32_t cc_pet_render(void* ctx,int32_t x,int32_t y,double t,double dt,double* out_period) CC_NOEXCEPT;
int32_t cc_pet_play(void* ctx,int32_t action,double t) CC_NOEXCEPT;
int32_t cc_pet_drag(void* ctx,int32_t held,double t) CC_NOEXCEPT;
int32_t cc_pet_reset(void* ctx) CC_NOEXCEPT;
int32_t cc_pet_clear(void* ctx) CC_NOEXCEPT;
int32_t cc_pet_hide(void* ctx) CC_NOEXCEPT;
int32_t cc_pet_stop_sounds(void* ctx) CC_NOEXCEPT;
int32_t cc_pet_volume(void* ctx,int32_t up,int32_t audible,double t) CC_NOEXCEPT;
int32_t cc_pet_get_state(void* ctx,CcPetState* out) CC_NOEXCEPT;
int32_t cc_pet_bake_poll(void* ctx,CcBakeStatus* out) CC_NOEXCEPT;
int32_t cc_pet_cancel_bake(void* ctx) CC_NOEXCEPT;
int32_t cc_cursor_create(int32_t shape,int32_t size_px,void** out) CC_NOEXCEPT;
int32_t cc_cursor_rasterize(int32_t shape,int32_t size_px,uint32_t* pixels,uint32_t capacity_pixels) CC_NOEXCEPT;
uint32_t cc_last_error(void* ctx,uint8_t* dst,uint32_t capacity) CC_NOEXCEPT;
int32_t cc_volume_new(void* hwnd,void** out) CC_NOEXCEPT;
void cc_volume_free(void* ctx) CC_NOEXCEPT;
int32_t cc_volume_reattach(void* ctx) CC_NOEXCEPT;
int32_t cc_volume_audible(void* ctx) CC_NOEXCEPT;
#ifdef __cplusplus
}
#endif
#undef CC_NOEXCEPT
