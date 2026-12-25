package com.rayhan.framepill

import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import android.provider.Settings
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import rikka.shizuku.Shizuku

class MainActivity : AppCompatActivity() {

    private val shizukuReqCode = 1001

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val pkgInput = EditText(this).apply {
            setText("com.kurogame.wutheringwaves.global")
            hint = "Package name game"
        }

        val startBtn = Button(this).apply { text = "Start FramePill" }
        val stopBtn = Button(this).apply { text = "Stop Overlay" }

        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 96, 48, 48)
            addView(pkgInput)
            addView(startBtn)
            addView(stopBtn)
        }
        setContentView(layout)

        startBtn.setOnClickListener {
            if (!Settings.canDrawOverlays(this)) {
                startActivity(Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION, Uri.parse("package:$packageName")))
                return@setOnClickListener
            }
            if (!Shizuku.pingBinder()) {
                Toast.makeText(this, "Shizuku belum aktif!", Toast.LENGTH_SHORT).show()
                return@setOnClickListener
            }
            if (Shizuku.checkSelfPermission() != PackageManager.PERMISSION_GRANTED) {
                Shizuku.requestPermission(shizukuReqCode)
                return@setOnClickListener
            }

            val intent = Intent(this, OverlayService::class.java).apply {
                putExtra("target_pkg", pkgInput.text.toString().trim())
            }
            startForegroundService(intent)
        }

        stopBtn.setOnClickListener {
            stopService(Intent(this, OverlayService::class.java))
        }
    }
}
