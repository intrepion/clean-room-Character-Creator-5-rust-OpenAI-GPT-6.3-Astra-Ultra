@file:Suppress("DEPRECATION")

package studio.sitterlight

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Color
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.text.InputType
import android.util.Log
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowInsets
import android.widget.Button
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView
import android.widget.Toast
import java.io.File
import java.nio.ByteBuffer
import org.json.JSONArray
import org.json.JSONObject

private const val OPEN = 4
private const val COPY = 1
private const val GLB = 2
private const val RIGGED = 3
private const val SIZE = 512
private val copper = Color.rgb(245, 182, 137)
private val graphite = Color.rgb(32, 32, 35)
private val chalk = Color.rgb(243, 240, 236)

private data class Camera(
    var yaw: Double = 0.0,
    var zoom: Double = 1.0,
    var body: Boolean = false,
    var clay: Boolean = false,
    var preview: Int = 0,
    var light: Int = 0
)

class StudioActivity : Activity() {
    private lateinit var draft: Draft
    private lateinit var picture: ImageView
    private lateinit var status: TextView
    private lateinit var toolbar: LinearLayout
    private lateinit var viewTools: LinearLayout
    private lateinit var groups: LinearLayout
    private lateinit var sliders: LinearLayout
    private lateinit var inspector: ScrollView
    private val renderer = HandlerThread("Portrait")
    private lateinit var worker: Handler
    private var generation = 0
    private var camera = Camera()
    private var group = "Face"
    private var dragX = 0f
    private var originX = 0f

    private fun dp(value: Int) = (resources.displayMetrics.density * value).toInt()
    private fun row() = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
    private fun stack() = row().apply { orientation = LinearLayout.VERTICAL }
    private fun scroll(line: LinearLayout) = HorizontalScrollView(this).apply {
        isHorizontalScrollBarEnabled = false
        addView(line)
    }
    private fun caption(label: String, size: Float = 16f) = TextView(this).apply {
        text = label
        textSize = size
        setTextColor(chalk)
        setPadding(dp(8), 0, dp(8), 0)
    }

    private fun button(label: String, selected: Boolean = false, action: () -> Unit): Button {
        return Button(this).apply {
            text = label
            textSize = 15f
            minWidth = dp(48)
            minHeight = dp(48)
            isAllCaps = false
            isSelected = selected
            setTextColor(if (selected) graphite else if (label == "Files") copper else chalk)
            backgroundTintList = ColorStateList.valueOf(if (selected) copper else Color.rgb(53, 53, 56))
            setOnClickListener { action() }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        renderer.start()
        worker = Handler(renderer.looper)
        draft = Draft(File(filesDir, "current.sitterlight"))
        try {
            draft.resume()
            if (draft.recovered) {
                failure(IllegalStateException("The working file could not be opened. Recovered the previous save."))
            } else if (draft.dirty) draft.save()
        } catch (e: Exception) {
            draft.install(Draft.fresh())
            failure(e)
        }
        layout()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        layout()
    }

    private fun layout() {
        val root = stack()
        root.setBackgroundColor(graphite)
        root.setOnApplyWindowInsetsListener { view, insets ->
            val safe = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            view.setPadding(safe.left + dp(8), safe.top, safe.right + dp(8), safe.bottom)
            insets
        }
        val title = row()
        title.addView(caption("Sitterlight", 21f), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        status = caption("", 13f)
        title.addView(status)
        title.addView(button("Files") { files() })
        root.addView(title, MATCH_PARENT, WRAP_CONTENT)
        val wide = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
        val panes = if (wide) row() else stack()
        val left = stack()
        val right = stack()
        fun half() = if (wide) LinearLayout.LayoutParams(0, MATCH_PARENT, 1f)
                     else LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f)
        fun fill() = LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f)
        panes.addView(left, half())
        panes.addView(right, half())
        root.addView(panes, fill())
        picture = ImageView(this).apply {
            scaleType = ImageView.ScaleType.FIT_CENTER
            contentDescription = "Character preview. Drag to turn or use the turn buttons."
            setOnClickListener { camera.yaw = 0.0; render() }
            setOnTouchListener { view, event ->
                when (event.actionMasked) {
                    MotionEvent.ACTION_DOWN -> { dragX = event.x; originX = event.x }
                    MotionEvent.ACTION_MOVE -> {
                        camera.yaw += (event.x - dragX) / dp(95).toDouble()
                        dragX = event.x
                        render()
                    }
                    MotionEvent.ACTION_UP -> if (kotlin.math.abs(event.x - originX) < dp(4)) {
                        view.performClick()
                    }
                }
                true
            }
        }
        left.addView(picture, fill())
        viewTools = row()
        left.addView(scroll(viewTools), MATCH_PARENT, WRAP_CONTENT)
        toolbar = row()
        right.addView(scroll(toolbar), MATCH_PARENT, WRAP_CONTENT)
        groups = row()
        right.addView(scroll(groups), MATCH_PARENT, WRAP_CONTENT)
        sliders = stack()
        inspector = ScrollView(this).apply { addView(sliders) }
        right.addView(inspector, fill())
        setContentView(root)
        refresh()
    }

    private fun failure(error: Exception) {
        val recovery = if (draft.dirty) "\nSave a copy before closing. Changes remain in memory." else ""
        AlertDialog.Builder(this).setTitle("Sitterlight")
            .setMessage((error.message ?: "Operation failed") + recovery)
            .setPositiveButton("OK", null).show()
    }

    private fun act(operation: () -> Unit) {
        try {
            operation()
        } catch (e: Exception) {
            failure(e)
        } finally {
            refresh()
        }
    }

    private fun edit(command: JSONObject) = act {
        draft.edit(command)
        if (draft.dirty && !draft.recovered) draft.save()
    }

    private fun command(name: String) = JSONObject().put("op", name)

    private fun choose(title: String, choices: List<String>, apply: (Int) -> Unit) {
        AlertDialog.Builder(this).setTitle(title)
            .setItems(choices.toTypedArray()) { _, index -> apply(index) }
            .setNegativeButton("Cancel", null).show()
    }

    private fun enter(title: String, value: String, numeric: Boolean, apply: (String) -> Unit) {
        val entry = EditText(this)
        if (numeric) entry.inputType = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_SIGNED
        entry.setText(value)
        entry.selectAll()
        AlertDialog.Builder(this).setTitle(title).setView(entry)
            .setPositiveButton("Apply") { _, _ -> apply(entry.text.toString()) }
            .setNegativeButton("Cancel", null).show()
    }

    private fun variations() {
        val names = draft.info.getJSONArray("variations").strings()
        choose("Variations", names + listOf("New variation…", "Rename…")) { index ->
            if (index < names.size) {
                edit(command("select").put("index", index))
            } else {
                val fork = index == names.size
                enter(if (fork) "New variation" else "Rename",
                    if (fork) "" else draft.info.getString("name"), false) { name ->
                    edit(command(if (fork) "fork" else "rename").put("name", name))
                }
            }
        }
    }

    private fun JSONArray.strings() = List(length()) { getString(it) }
    private fun JSONArray.records() = List(length()) { getJSONObject(it) }

    private fun refresh() {
        val info = draft.info
        status.text = if (draft.dirty) "Unsaved" else "Local"
        toolbar.removeAllViews()
        toolbar.addView(button(info.getString("name") + " ▾", true) { variations() })
        toolbar.addView(button("Undo") { edit(command("undo")) }.apply {
            isEnabled = info.getBoolean("canUndo")
            if (!isEnabled) alpha = 0.45f
        })
        toolbar.addView(button("Redo") { edit(command("redo")) }.apply {
            isEnabled = info.getBoolean("canRedo")
            if (!isEnabled) alpha = 0.45f
        })
        toolbar.addView(button("Reset $group") { edit(command("reset").put("group", group)) })
        val controls = info.getJSONArray("controls").records()
        groups.removeAllViews()
        for (name in controls.map { it.getString("group") }.distinct()) {
            groups.addView(button(name, name == group) {
                group = name
                camera.body = name == "Body" || name == "Clothing"
                camera.zoom = 1.0
                inspector.scrollTo(0, 0)
                refresh()
            })
        }
        sliders.removeAllViews()
        for (control in controls.filter { it.getString("group") == group }) {
            val id = control.getString("id")
            val label = control.getString("label")
            val value = info.getJSONObject("values").getInt(id)
            val options = info.getJSONObject("options").optJSONArray(id)?.strings()
            fun set(next: Int) {
                if (next != value) edit(command("edit").put("id", id).put("value", next))
            }
            if (options != null) {
                sliders.addView(button("$label   ·   ${options[value]}") { choose(label, options, ::set) },
                    MATCH_PARENT, WRAP_CONTENT)
                continue
            }
            val minValue = control.getInt("min")
            val maxValue = control.getInt("max")
            val item = row()
            item.addView(caption(label), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
            val amount = button(value.toString()) {
                enter("$label · $minValue to $maxValue", value.toString(), true) { text ->
                    val next = text.toIntOrNull()
                    if (next == null) failure(IllegalArgumentException("Enter an integer."))
                    else set(next)
                }
            }
            amount.contentDescription = "$label, enter value $value"
            item.addView(amount)
            sliders.addView(item, MATCH_PARENT, WRAP_CONTENT)
            sliders.addView(SeekBar(this).apply {
                min = minValue
                max = maxValue
                progress = value
                contentDescription = label
                minHeight = dp(36)
                progressTintList = ColorStateList.valueOf(copper)
                thumbTintList = progressTintList
                setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                    var tracking = false
                    override fun onStartTrackingTouch(bar: SeekBar) { tracking = true }
                    override fun onProgressChanged(bar: SeekBar, next: Int, fromUser: Boolean) {
                        amount.text = next.toString()
                        if (fromUser && tracking) render(id, next)
                        if (fromUser && !tracking) set(next)
                    }
                    override fun onStopTrackingTouch(bar: SeekBar) {
                        tracking = false
                        if (bar.progress == value) render() else set(bar.progress)
                    }
                })
            }, MATCH_PARENT, WRAP_CONTENT)
        }
        cameraControls()
    }

    private fun cameraControls() {
        val poses = draft.info.getJSONArray("previews").records()
        val lights = listOf("Studio", "Side", "Daylight")
        viewTools.removeAllViews()
        viewTools.addView(button(if (camera.body) "Portrait" else "Full body") {
            camera.body = !camera.body
            camera.zoom = 1.0
            cameraControls()
        })
        viewTools.addView(button(poses[camera.preview].getString("label")) {
            choose("Pose preview", poses.map { it.getString("label") }) { index ->
                camera.preview = index
                camera.body = poses[index].getBoolean("body")
                camera.zoom = 1.0
                cameraControls()
            }
        })
        viewTools.addView(button(if (camera.clay) "Materials" else "Clay") {
            camera.clay = !camera.clay
            cameraControls()
        })
        viewTools.addView(button(lights[camera.light]) {
            choose("Lighting", lights) { camera.light = it; cameraControls() }
        })
        viewTools.addView(button("Turn left") { camera.yaw -= 0.25; render() })
        viewTools.addView(button("Turn right") { camera.yaw += 0.25; render() })
        viewTools.addView(button("Zoom in") { camera.zoom = minOf(3.0, camera.zoom * 1.15); render() })
        viewTools.addView(button("Zoom out") { camera.zoom = maxOf(0.4, camera.zoom / 1.15); render() })
        viewTools.addView(button("Profile") { camera.yaw = Math.PI / 2; render() })
        viewTools.addView(button("Recenter") { camera = Camera(); cameraControls() })
        render()
    }

    private fun render(dragId: String? = null, value: Int = 0) {
        val token = ++generation
        val project = draft.project
        val request = command("render").put("width", SIZE).put("height", SIZE)
            .put("yaw", camera.yaw).put("body", camera.body).put("zoom", camera.zoom)
            .put("preview", camera.preview).put("light", camera.light).put("clay", camera.clay)
        if (dragId != null) request.put("drag", JSONObject().put("id", dragId).put("value", value))
        worker.removeCallbacksAndMessages(null)
        worker.postDelayed({
            val start = System.nanoTime()
            val result = runCatching {
                val bytes = Bridge.call(project, request.toString())
                check(bytes.size == SIZE * SIZE * 4)
                val bitmap = Bitmap.createBitmap(SIZE, SIZE, Bitmap.Config.ARGB_8888)
                bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(bytes))
                val ms = (System.nanoTime() - start) / 1e6
                Log.i("Sitterlight", "RGBA bytes ${bytes.size}, render and transfer $ms ms")
                bitmap
            }
            runOnUiThread {
                if (token == generation && !isDestroyed) {
                    picture.setImageBitmap(result.getOrNull())
                    if (result.isFailure) {
                        status.text = "No preview"
                        Toast.makeText(this, "Preview unavailable. Editing and export still work.",
                            Toast.LENGTH_LONG).show()
                    } else {
                        status.text = if (draft.dirty) "Unsaved" else "Local"
                    }
                }
            }
        }, 85L)
    }

    private fun files() {
        val choices = listOf("Save locally", "Save a copy…", "Export GLB…", "Export rigged GLB…",
            "Open project…", "New study", "Restore previous save")
        choose("Files", if (draft.dirty) choices.take(4) else choices) { index ->
            when (index) {
                0 -> act { draft.save() }
                COPY, GLB, RIGGED -> {
                    val title = when (index) {
                        COPY -> "Study.sitterlight"
                        GLB -> "Character.glb"
                        else -> "Rigged.glb"
                    }
                    startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                        type = if (index == COPY) "application/octet-stream" else "model/gltf-binary"
                        addCategory(Intent.CATEGORY_OPENABLE)
                        putExtra(Intent.EXTRA_TITLE, title)
                    }, index)
                }
                OPEN -> startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    type = "*/*"
                    addCategory(Intent.CATEGORY_OPENABLE)
                }, OPEN)
                5 -> act { draft.install(Draft.fresh()); camera = Camera(); draft.save() }
                6 -> act { draft.recover(); draft.save() }
            }
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        act {
            if (requestCode == OPEN) {
                check(!draft.dirty) { "Save a copy before opening another project." }
                draft.install(checkNotNull(contentResolver.openInputStream(uri)).use(Draft::read))
                camera = Camera()
                draft.save()
            } else {
                val bytes = if (requestCode == COPY) draft.project else {
                    Bridge.call(draft.project, command("export").put("rigged", requestCode == RIGGED).toString())
                }
                checkNotNull(contentResolver.openOutputStream(uri, "wt")).use { it.write(bytes) }
                Toast.makeText(this, "Saved ${bytes.size} bytes", Toast.LENGTH_SHORT).show()
            }
        }
    }

    override fun onDestroy() {
        generation++
        worker.removeCallbacksAndMessages(null)
        renderer.quitSafely()
        super.onDestroy()
    }
}
