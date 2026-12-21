package studio.sitterlight
import java.io.File
import java.io.InputStream
import java.io.ByteArrayOutputStream
import org.json.JSONObject


object Bridge {
    init { System.loadLibrary("sitterlight") }

    @JvmStatic private external fun requestV1(project: ByteArray, request: ByteArray): ByteArray

    fun call(project: ByteArray, message: String): ByteArray {
        val packet = requestV1(project, message.encodeToByteArray())
        check(packet.isNotEmpty()) { "Missing native response" }
        check(packet[0] == 0.toByte()) { packet.decodeToString(1) }
        return packet.copyOfRange(1, packet.size)
    }
}

class Draft(private val file: File) {
    lateinit var info: JSONObject
        private set
    lateinit var project: ByteArray
        private set
    private var expected: String? = null

    val dirty get() = info.getString("fingerprint") != expected

    companion object {
        fun read(input: InputStream): ByteArray {
            val stream = ByteArrayOutputStream()
            val buffer = ByteArray(8192)
            while (true) {
                val n = input.read(buffer)
                if (n < 0) break
                check(stream.size() + n <= 2 * 1024 * 1024) { "File exceeds 2 MiB." }
                stream.write(buffer, 0, n)
            }
            return stream.toByteArray()
        }

        fun fresh() = Bridge.call(byteArrayOf(), """{"op":"new"}""")
    }

    var recovered = false
        private set
    private val backup = File(file.path + ".bak")

    fun resume() {
        recovered = false
        if (file.exists()) {
            try {
                install(file.inputStream().use(::read))
                expected = info.getString("fingerprint")
                return
            } catch (error: Exception) {
                if (!backup.exists()) throw error
            }
        }
        if (backup.exists()) {
            recover()
            recovered = true
        } else install(fresh())
        expected = null
    }

    fun recover() = install(backup.inputStream().use(::read))

    fun install(input: ByteArray) {
        val validated = Bridge.call(input, """{"op":"normalize"}""")
        info = JSONObject(Bridge.call(validated, """{"op":"view"}""").decodeToString())
        project = validated
    }

    fun edit(command: JSONObject) {
        val message = JSONObject().put("op", "apply").put("command", command)
        install(Bridge.call(project, message.toString()))
    }

    fun save() {
        check(!recovered) { "Recovered the previous save. Keep a separate copy." }
        val message = JSONObject().put("op", "store").put("path", file.absolutePath)
        expected?.let { message.put("expected", it) }
        expected = Bridge.call(project, message.toString()).decodeToString()
    }
}
