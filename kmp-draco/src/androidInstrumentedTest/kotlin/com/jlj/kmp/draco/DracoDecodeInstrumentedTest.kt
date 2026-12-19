package com.jlj.kmp.draco

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test
import org.junit.runner.RunWith

/**
 * @CreateDate: 2026/11/18
 * @Author: jlj
 * @Description: arm64 真机/模拟器：JNI mesh decode + encode roundtrip 冒烟（ADR 0004 / ABI 3）。
 */
@RunWith(AndroidJUnit4::class)
class DracoDecodeInstrumentedTest {
    @Test
    fun tokyoPrim0_decode_hasPositions() {
        val ctx = InstrumentationRegistry.getInstrumentation().context
        val bytes = ctx.assets.open("tokyo_prim0.drc").use { it.readBytes() }
        assertTrue("fixture empty", bytes.isNotEmpty())
        val mesh = try {
            Draco.mesh.decode(bytes)
        } catch (t: Throwable) {
            fail("Draco.mesh.decode threw: ${t.javaClass.simpleName}: ${t.message}")
            return
        }
        assertTrue("numPoints", mesh.numPoints > 0)
        assertTrue("indices", mesh.indices.isNotEmpty())
        val pos = mesh.attributeByUniqueId(2) ?: mesh.named(DecodedMesh.AttrType.POSITION)
        requireNotNull(pos) { "missing POSITION" }
        assertTrue("positions", pos.values.size >= mesh.numPoints * 3)
    }

    @Test
    fun mesh_encode_decode_roundtrip() {
        val mesh = DecodedMesh(
            numPoints = 3,
            indices = intArrayOf(0, 1, 2),
            attributes = arrayOf(
                DecodedAttribute(
                    uniqueId = 0,
                    attrType = DecodedMesh.AttrType.POSITION,
                    numComponents = 3,
                    values = floatArrayOf(0f, 0f, 0f, 1f, 0f, 0f, 0f, 1f, 0f),
                ),
            ),
        )
        val encoded = Draco.mesh.encode(mesh)
        assertTrue("encode empty", encoded.isNotEmpty())
        val back = Draco.mesh.decode(encoded)
        assertEquals(3, back.numPoints)
        assertEquals(3, back.indices.size)
        assertTrue(
            "POSITION",
            (back.named(DecodedMesh.AttrType.POSITION)?.values?.size ?: 0) >= 9,
        )
    }

    @Test
    fun pointCloud_encode_decode_roundtrip() {
        val cloud = DecodedPointCloud(
            numPoints = 2,
            attributes = arrayOf(
                DecodedAttribute(
                    uniqueId = 0,
                    attrType = DecodedMesh.AttrType.POSITION,
                    numComponents = 3,
                    values = floatArrayOf(0f, 0f, 0f, 1f, 2f, 3f),
                ),
            ),
        )
        val encoded = Draco.pointCloud.encode(cloud)
        assertTrue("encode empty", encoded.isNotEmpty())
        val back = Draco.pointCloud.decode(encoded)
        assertEquals(2, back.numPoints)
        assertTrue(
            "POSITION",
            (back.named(DecodedMesh.AttrType.POSITION)?.values?.size ?: 0) >= 6,
        )
    }

    @Test
    fun animation_encode_decode_roundtrip() {
        val anim = DecodedAnimation(
            numFrames = 2,
            timestamps = floatArrayOf(0f, 1f),
            tracks = arrayOf(
                DecodedAttribute(
                    uniqueId = 0,
                    attrType = DecodedMesh.AttrType.GENERIC,
                    numComponents = 1,
                    values = floatArrayOf(0f, 1f),
                ),
            ),
        )
        val encoded = Draco.animation.encode(anim)
        assertTrue("encode empty", encoded.isNotEmpty())
        val back = Draco.animation.decode(encoded)
        assertEquals(2, back.numFrames)
        assertEquals(2, back.timestamps.size)
        assertTrue(back.tracks.isNotEmpty())
    }

    @Test(expected = DracoException::class)
    fun empty_throws() {
        Draco.mesh.decode(ByteArray(0))
    }

    @Test(expected = DracoException::class)
    fun mesh_fed_pointCloud_throws() {
        val cloud = DecodedPointCloud(
            numPoints = 1,
            attributes = arrayOf(
                DecodedAttribute(
                    uniqueId = 0,
                    attrType = DecodedMesh.AttrType.POSITION,
                    numComponents = 3,
                    values = floatArrayOf(0f, 0f, 0f),
                ),
            ),
        )
        val pcBytes = Draco.pointCloud.encode(cloud)
        Draco.mesh.decode(pcBytes)
    }
}
