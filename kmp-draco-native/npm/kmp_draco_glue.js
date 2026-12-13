/* Host: load kmp_draco_native.js then this file; await wasm_bindgen(bytes|url) before decode. */
(function (global) {
  function api() {
    return global.wasm_bindgen;
  }
  function ready() {
    var w = api();
    return !!w && typeof w.kmpDracoDecode === "function";
  }
  global.__kmpDraco = {
    abiVersion: function () {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      return api().kmpDracoAbiVersion();
    },
    decode: function (u8, skipAttrMask) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      if (skipAttrMask == null || skipAttrMask === 0) {
        return api().kmpDracoDecode(u8);
      }
      return api().kmpDracoDecodeWithOptions(u8, skipAttrMask >>> 0);
    },
    decodePointCloud: function (u8, skipAttrMask) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      if (skipAttrMask == null || skipAttrMask === 0) {
        return api().kmpDracoDecodePointCloud(u8);
      }
      return api().kmpDracoDecodePointCloudWithOptions(u8, skipAttrMask >>> 0);
    },
  };
})(typeof self !== "undefined" ? self : this);
