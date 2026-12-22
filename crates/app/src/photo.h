#pragma once

#include <cstdint>

#include "rust/cxx.h"

namespace klappe {

// The image at `path` as a new JPEG of its pixels: turned as its metadata says, at most
// `maxEdge` wide or high, in sRGB, without any metadata. Empty when it cannot be read.
rust::Vec<std::uint8_t> shrinkPhoto(rust::Str path, std::int32_t maxEdge, std::int32_t quality);

}
