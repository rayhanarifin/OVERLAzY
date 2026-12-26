package com.rayhan.framepill

import android.app.*
import android.content.Context
import android.content.Intent
import android.graphics.*
import android.os.IBinder
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import rikka.shizuku.Shizuku
import java.io.BufferedReader
import java.io.InputStreamReader
import kotlin.concurrent.thread

class OverlayService : Service() {

    private lateinit var windowManager: WindowManager
    private lateinit var pillView: PillOverlayView
    private var process: Process? = null
    @Volatile private var running = true

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val pkg = intent?.getStringExtra("target_pkg") ?: "com.kurogame.wutheringwaves.global"
        startForegroundNotification()
        setupOverlay()
        startRustDaemon(pkg)
        return START_STICKY
    }

    private fun startForegroundNotification() {
        val channelId = "framepill_channel"
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.createNotificationChannel(
            NotificationChannel(channelId, "FramePill Overlay", NotificationManager.IMPORTANCE_LOW)
        )
        val notif = Notification.Builder(this, channelId)
            .setContentTitle("FramePill Active")
            .setContentText("Monitoring game performance...")
            .setSmallIcon(android.R.drawable.ic_menu_compass)
            .build()
        startForeground(1, notif)
    }

    private fun setupOverlay() {
        windowManager = getSystemService(WINDOW_SERVICE) as WindowManager
        pillView = PillOverlayView(this)

        val params = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = 24
            y = 120
        }

        var initialX = 0
        var initialY = 0
        var touchX = 0f
        var touchY = 0f
        pillView.setOnTouchListener { _, event ->
            when (event.action) {
                MotionEvent.ACTION_DOWN -> {
                    initialX = params.x; initialY = params.y
                    touchX = event.rawX; touchY = event.rawY
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    params.x = initialX + (event.rawX - touchX).toInt()
                    params.y = initialY + (event.rawY - touchY).toInt()
                    windowManager.updateViewLayout(pillView, params)
                    true
                }
                else -> false
            }
        }

        windowManager.addView(pillView, params)
    }

    private fun startRustDaemon(targetPkg: String) {
        val binPath = "${applicationInfo.nativeLibraryDir}/libframepill.so"
        thread(isDaemon = true) {
            try {
                val method = Shizuku::class.java.getDeclaredMethod(
                    "newProcess",
                    Array<String>::class.java,
                    Array<String>::class.java,
                    String::class.java
                )
                method.isAccessible = true
                val proc = method.invoke(
                    null,
                    arrayOf(binPath, targetPkg, "--interval", "500"),
                    null,
                    null
                ) as Process
                process = proc

                // Pantau stderr di thread terpisah agar error langsung kelihatan di overlay
                thread(isDaemon = true) {
                    try {
                        val errReader = BufferedReader(InputStreamReader(proc.errorStream))
                        while (running) {
                            val errLine = errReader.readLine() ?: break
                            pillView.post { pillView.setStatus("Err: ${errLine.take(18)}") }
                        }
                    } catch (_: Exception) {
                    }
                }

                val reader = BufferedReader(InputStreamReader(proc.inputStream))
                while (running) {
                    val line = reader.readLine() ?: break
                    when {
                        line.startsWith("FPS:") -> {
                            val fps = Regex("""FPS:\s+([0-9.]+)""").find(line)?.groupValues?.get(1)?.toFloatOrNull() ?: 0f
                            val ft = Regex("""FT:\s+([0-9.]+)""").find(line)?.groupValues?.get(1)?.toFloatOrNull() ?: 0f
                            val temp = Regex("""Temp:\s+([0-9.]+)""").find(line)?.groupValues?.get(1) ?: "--"
                            pillView.post { pillView.updateMetrics(fps, ft, temp) }
                        }
                        line.startsWith("[WAIT]") -> pillView.post { pillView.setStatus("No layer...") }
                        line.startsWith("[INFO]") -> pillView.post { pillView.setStatus("Locked!") }
                    }
                }

                if (running) {
                    val code = runCatching { proc.waitFor() }.getOrDefault(-1)
                    pillView.post { pillView.setStatus("Exit: $code") }
                }
            } catch (e: Exception) {
                pillView.post { pillView.setStatus("Err: ${e.message?.take(18)}") }
            }
        }
    }

    override fun onDestroy() {
        running = false
        process?.destroy()
        if (::pillView.isInitialized) windowManager.removeView(pillView)
        super.onDestroy()
    }
}

class PillOverlayView(context: Context) : View(context) {
    private val bgPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(185, 18, 18, 22)
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textSize = 30f
        typeface = Typeface.MONOSPACE
    }
    private val linePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.parseColor("#4ADE80")
        strokeWidth = 3f
        style = Paint.Style.STROKE
    }

    private var labelText = "Waiting..."
    private val ftHistory = ArrayDeque<Float>(30)
    private val rect = RectF()
    private val path = Path()

    fun updateMetrics(fps: Float, frameTimeMs: Float, temp: String) {
        labelText = String.format("%.0f FPS  %s°C", fps, temp)
        if (ftHistory.size >= 30) ftHistory.removeFirst()
        ftHistory.addLast(frameTimeMs)
        linePaint.color = when {
            frameTimeMs > 33f -> Color.parseColor("#F87171")
            frameTimeMs > 20f -> Color.parseColor("#FACC15")
            else -> Color.parseColor("#4ADE80")
        }
        invalidate()
    }

    fun setStatus(msg: String) {
        labelText = msg
        invalidate()
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(380, 68)
    }

    override fun onDraw(canvas: Canvas) {
        rect.set(0f, 0f, width.toFloat(), height.toFloat())
        canvas.drawRoundRect(rect, 34f, 34f, bgPaint)
        canvas.drawText(labelText, 24f, 44f, textPaint)

        if (ftHistory.size > 1) {
            path.reset()
            val startX = 240f
            val chartW = 115f
            val chartH = 38f
            val maxFt = (ftHistory.maxOrNull() ?: 33f).coerceAtLeast(33f)

            ftHistory.forEachIndexed { i, ft ->
                val x = startX + (i.toFloat() / 29f) * chartW
                val y = 52f - (ft / maxFt).coerceIn(0f, 1f) * chartH
                if (i == 0) path.moveTo(x, y) else path.lineTo(x, y)
            }
            canvas.drawPath(path, linePaint)
        }
    }
}
