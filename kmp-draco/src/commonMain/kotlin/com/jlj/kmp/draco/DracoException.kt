package com.jlj.kmp.draco

/**
 * @CreateDate: 2026/12/18
 * @Author: jlj
 * @Description: Draco 编解码失败（空缓冲 / 种类不符 / 无 POSITION 等）。ADR 0004。
 */
class DracoException(message: String, cause: Throwable? = null) :
    RuntimeException(message, cause)
