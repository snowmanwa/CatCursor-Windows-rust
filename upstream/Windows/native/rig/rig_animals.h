// Bridge between generated skin data and hand-written hook adapters.
#pragma once
#include "animals_gen.h"
#include "animal_hooks.h"

namespace cc {

inline const ccgen::SkinDef* findSkin(const char* key) {
    if (!key) return nullptr;
    const ccgen::SkinDef* skins = ccgen::allSkins();
    for (int i = 0; i < ccgen::kSkinCount; i++)
        if (std::strcmp(skins[i].key, key) == 0) return &skins[i];
    return nullptr;
}

// A skin can render natively when its whole JS hook family is registered and
// every hook it requires is implemented by that family adapter.
inline const AnimalHooks* hooksForSkin(const ccgen::SkinDef& skin) {
    const AnimalHooks* hooks = findFamilyHooks(skin.family);
    if (!hooks) return nullptr;
    if ((skin.jsHooks & ~hooks->supports()) != 0) return nullptr;
    return hooks;
}

inline bool skinRenderable(const ccgen::SkinDef& skin) {
    return hooksForSkin(skin) != nullptr;
}

} // namespace cc
