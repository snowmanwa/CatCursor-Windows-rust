// Species hook registry for the native C++ rig.
//
// Data comes from the generated animals_gen.h. Behaviour is implemented once
// per reusable JS hook family (for example all dogs share one canine adapter),
// and every skin in skins.json currently has a complete adapter.
#pragma once
#include "species_hooks.h"
#include "panda_hooks.h"
#include "dog_exact.h"
#include "small_exact.h"
#include "retriever_exact.h"
inline const cc::HamsterExactHooks& hamsterExactHooks() { static cc::HamsterExactHooks h{}; return h; }
inline const cc::RabbitExactHooks& rabbitExactHooks() { static cc::RabbitExactHooks h{}; return h; }
inline const cc::DogHooks& dogExactHooks() { static cc::DogHooks h{}; return h; }
inline const cc::rt::RetrieverExactHooks& retrieverExactHooks() { static cc::rt::RetrieverExactHooks h{}; return h; }
#include <cstring>

namespace cc {

struct StandardHooks final : AnimalHooks {
    const char* family() const override { return "standard"; }
    uint32_t supports() const override { return 0; }
};
inline const StandardHooks& standardHooks() {
    static const StandardHooks hooks;
    return hooks;
}

struct FamilySlot {
    const char* family;
    const AnimalHooks* hooks; // nullptr = not ported yet
    uint32_t provides;        // HookBit mask implemented by hooks
    const char* status;
};

inline const FamilySlot* allFamilySlots(int& count) {
    static const FamilySlot slots[] = {
        { "standard", &standardHooks(), 0, "implemented: built-in cat pipeline" },
        { "calico", &calicoHooks(), HK_PAINT, "implemented: coat paint rasterizer" },
        { "golden_shaded", &goldenHooks(), HK_PAINT, "implemented: gradient coat paint" },
        { "panda", &pandaHooks(), HK_FACE|HK_EARS|HK_SKULL|HK_PAINT, "implemented: raster coat + face + ears + skull lumps" },
        { "maodie", &maodieHooks(), HK_FACE|HK_EARS|HK_PAINT, "implemented: raster coat + face + folding ears" },
        { "canine", &dogExactHooks(), HK_EARS|HK_SKULL|HK_PAINT|HK_POSE, "implemented: exact canine module (dog/pug/dachshund)" },
        { "canine_upstream", &retrieverExactHooks(), HK_EARS|HK_SKULL|HK_PAINT|HK_POSE|HK_LUMPS, "implemented: exact upstream golden retriever module" },
        { "hamster", &hamsterExactHooks(), HK_FACE|HK_EARS|HK_SKULL|HK_PAINT|HK_POSE, "implemented: exact hamster module" },
        { "rabbit", &rabbitExactHooks(), HK_FACE|HK_EARS|HK_SKULL|HK_PAINT|HK_POSE|HK_LUMPS, "implemented: exact rabbit module" },
        { "hamster_upstream", &hamsterExactHooks(), HK_FACE|HK_EARS|HK_SKULL|HK_PAINT|HK_POSE, "implemented: exact hamster module" },
        { "rabbit_upstream", &rabbitExactHooks(), HK_FACE|HK_EARS|HK_SKULL|HK_PAINT|HK_POSE|HK_LUMPS, "implemented: exact rabbit module" },
    };
    count = (int)(sizeof(slots) / sizeof(slots[0]));
    return slots;
}

inline const FamilySlot* findFamilySlot(const char* family) {
    if (!family) return nullptr;
    int n = 0;
    const FamilySlot* slots = allFamilySlots(n);
    for (int i = 0; i < n; i++)
        if (std::strcmp(slots[i].family, family) == 0) return &slots[i];
    return nullptr;
}

// Returns the adapter for a family, or nullptr when the family is not ported.
inline const AnimalHooks* findFamilyHooks(const char* family) {
    const FamilySlot* slot = findFamilySlot(family ? family : "standard");
    if (!slot) return nullptr;
    return slot->hooks; // standard slot is always populated
}

} // namespace cc


