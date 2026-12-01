package dev.trickcal.admin

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { MaterialTheme(colorScheme = if (isSystemInDarkThemeCompat()) darkColorScheme() else lightColorScheme()) { AdminApp() } }
    }
}

@Composable
private fun isSystemInDarkThemeCompat() = androidx.compose.foundation.isSystemInDarkTheme()

private const val PREFS = "admin"

private fun loadPairing(ctx: Context): Pairing? {
    val p = ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
    return Pairing.fromStored(p.getString("urls", null), p.getString("url", null), p.getString("token", null))
}

private fun saveUrls(ctx: Context, urls: List<String>) {
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
        .putString("urls", org.json.JSONArray(urls).toString()).remove("url").apply()
}

private fun savePairing(ctx: Context, pairing: Pairing?) {
    ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().apply {
        if (pairing == null) clear() else putString("urls", org.json.JSONArray(pairing.urls).toString()).remove("url").putString("token", pairing.token)
    }.apply()
}

@Composable
fun AdminApp() {
    val ctx = LocalContext.current
    var pairing by remember { mutableStateOf(loadPairing(ctx)) }
    var tab by remember { mutableIntStateOf(0) }
    Scaffold(
        bottomBar = {
            NavigationBar {
                listOf("대시보드", "로그", "설정").forEachIndexed { i, label ->
                    NavigationBarItem(selected = tab == i, onClick = { tab = i }, icon = {}, label = { Text(label) })
                }
            }
        },
    ) { pad ->
        Box(Modifier.padding(pad).fillMaxSize()) {
            val p = pairing
            val api = remember(p) { p?.let { Api(it) { urls -> saveUrls(ctx, urls) } } }
            when {
                tab == 2 || api == null -> SettingsScreen(p, api) { new -> savePairing(ctx, new); pairing = new; if (new != null) tab = 0 }
                tab == 0 -> Dashboard(api)
                else -> LogsScreen(api)
            }
        }
    }
}

@Composable
private fun Dashboard(api: Api) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var status by remember { mutableStateOf<Status?>(null) }
    var events by remember { mutableStateOf<List<Event>>(emptyList()) }
    var error by remember { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }

    suspend fun refresh() {
        try {
            status = api.status(); events = api.events(); error = null
        } catch (e: Exception) {
            error = e.message ?: "연결 실패: Tailscale이 켜져 있는지 확인하세요"
        }
    }
    fun act(block: suspend () -> Status) {
        scope.launch {
            busy = true
            try { status = block(); error = null } catch (e: Exception) { error = e.message ?: "요청 실패" }
            busy = false
            refresh()
        }
    }
    LaunchedEffect(api) { while (true) { refresh(); delay(5_000) } }

    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        UpdatePanel(api, showWhenCurrent = false)
        error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
        val s = status
        val (label, color) = when (s?.state) {
            "running" -> "실행 중" to Color(0xFF2E7D32)
            "starting" -> "시작 중" to Color(0xFFEF6C00)
            "stopped" -> "꺼짐" to Color.Gray
            "error" -> "오류" to Color(0xFFC62828)
            else -> "확인 중" to Color.Gray
        }
        Card { Column(Modifier.padding(16.dp).fillMaxWidth()) {
            Text("서버 상태", style = MaterialTheme.typography.labelMedium)
            Text(label, color = color, fontSize = 32.sp, fontWeight = FontWeight.Bold)
            s?.uptimeS?.let { Text("가동 시간 ${formatDuration(it)}") }
            s?.commit?.let { Text("배포 버전: $it", fontSize = 12.sp) }
            s?.let { st ->
                Text(backupLine(st), fontSize = 12.sp, color = if (st.backupError != null) MaterialTheme.colorScheme.error else Color.Unspecified)
            }
            s?.lastError?.let { Text("마지막 오류: $it", color = MaterialTheme.colorScheme.error) }
        } }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(onClick = { act { api.start() } }, enabled = !busy && s?.state != "running" && s?.state != "starting") { Text("켜기") }
            OutlinedButton(onClick = { act { api.stop() } }, enabled = !busy && s?.state != "stopped") { Text("끄기") }
            OutlinedButton(onClick = { act { api.restart() } }, enabled = !busy) { Text("재시작") }
        }
        Card { Column(Modifier.padding(16.dp).fillMaxWidth()) {
            Text("접속 링크", style = MaterialTheme.typography.labelMedium)
            val url = s?.url
            SelectionContainer { Text(url ?: "없음 (서버가 꺼져 있거나 시작 중)") }
            if (url != null) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TextButton(onClick = {
                    (ctx.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("link", url))
                }) { Text("복사") }
                TextButton(onClick = {
                    ctx.startActivity(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, url), "링크 공유"))
                }) { Text("공유") }
            }
        } }
        Card { Column(Modifier.padding(16.dp).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text("게임", style = MaterialTheme.typography.labelMedium)
            Text("접속자 ${s?.connections ?: "-"}" + (s?.maxConnections?.let { " / $it" } ?: ""))
            Text("방 ${s?.rooms ?: "-"}" + (s?.maxRooms?.let { " / $it" } ?: ""))
            Text("프로세스: " + (s?.processes?.joinToString { (n, alive) -> "$n ${if (alive) "●" else "○"}" } ?: "-"))
        } }
        Card { Column(Modifier.padding(16.dp).fillMaxWidth()) {
            Text("PC", style = MaterialTheme.typography.labelMedium)
            Text("CPU ${"%.0f".format(s?.cpuPercent ?: 0.0)}%  ·  메모리 ${s?.memUsedMb ?: 0} / ${s?.memTotalMb ?: 0} MB")
        } }
        Card { Column(Modifier.padding(16.dp).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text("최근 이벤트", style = MaterialTheme.typography.labelMedium)
            if (events.isEmpty()) Text("없음")
            val fmt = SimpleDateFormat("MM-dd HH:mm:ss", Locale.KOREA)
            events.take(15).forEach { Text("${fmt.format(Date(it.at * 1000))}  ${it.kind}  ${it.detail}", fontSize = 12.sp) }
        } }
        Text("앱 버전 ${Updater.installedName()}", fontSize = 12.sp, color = Color.Gray)
    }
}

@Composable
private fun LogsScreen(api: Api) {
    var proc by remember { mutableStateOf("server") }
    var text by remember { mutableStateOf("") }
    LaunchedEffect(proc, api) {
        while (true) {
            text = try { api.logs(proc) } catch (e: Exception) { e.message ?: "불러오기 실패" }
            delay(5_000)
        }
    }
    Column(Modifier.fillMaxSize().padding(8.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("server" to "게임 서버", "client" to "클라이언트", "tunnel" to "터널").forEach { (id, label) ->
                FilterChip(selected = proc == id, onClick = { proc = id }, label = { Text(label) })
            }
        }
        Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState(), reverseScrolling = true).horizontalScroll(rememberScrollState())) {
            SelectionContainer { Text(text, fontFamily = FontFamily.Monospace, fontSize = 11.sp) }
        }
    }
}

@Composable
private fun SettingsScreen(current: Pairing?, api: Api?, onChange: (Pairing?) -> Unit) {
    val ctx = LocalContext.current
    var manual by remember { mutableStateOf("") }
    var message by remember { mutableStateOf<String?>(null) }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp), horizontalAlignment = Alignment.Start) {
        Text("앱 버전 ${Updater.installedName()}", style = MaterialTheme.typography.titleLarge)
        if (api != null) UpdatePanel(api, showWhenCurrent = true)
        Text("PC 연결", style = MaterialTheme.typography.titleLarge)
        Text(if (current == null) "연결되지 않음" else "연결됨: ${current.url}")
        Text("서버는 PC에서만 실행됩니다. 이 앱은 리모콘입니다.\n1. 휴대폰과 PC에 Tailscale을 켜고 같은 계정으로 로그인\n2. PC 트레이 → '휴대폰 연결 (QR)'\n3. 아래 버튼으로 QR 스캔", fontSize = 14.sp)
        Button(onClick = {
            GmsBarcodeScanning.getClient(ctx).startScan()
                .addOnSuccessListener { code ->
                    val p = code.rawValue?.let(Pairing::parse)
                    if (p == null) message = "올바른 연결 QR이 아닙니다" else { message = null; onChange(p) }
                }
                .addOnFailureListener { message = "스캔 실패: ${it.message}" }
        }) { Text("QR 스캔") }
        OutlinedTextField(manual, { manual = it }, label = { Text("또는 QR 내용 붙여넣기") }, modifier = Modifier.fillMaxWidth())
        TextButton(onClick = {
            val p = Pairing.parse(manual.trim())
            if (p == null) message = "형식이 올바르지 않습니다" else { message = null; onChange(p) }
        }) { Text("붙여넣은 내용으로 연결") }
        if (current != null) OutlinedButton(onClick = { onChange(null) }) { Text("연결 해제") }
        message?.let { Text(it, color = MaterialTheme.colorScheme.error) }
    }
}

/** Version whose popup was already shown (or dismissed) in this app process. */
private var popupShownFor by mutableStateOf<Long?>(null)

/** Offers the PC's newer app build and installs it. Checks once when shown, or on demand. */
@Composable
private fun UpdatePanel(api: Api, showWhenCurrent: Boolean) {
    val ctx = LocalContext.current
    val scope = rememberCoroutineScope()
    var update by remember(api) { mutableStateOf<AppUpdate?>(null) }
    var progress by remember { mutableStateOf<Float?>(null) }
    var message by remember { mutableStateOf<String?>(null) }
    suspend fun check() {
        message = null
        update = try { api.appVersion() } catch (e: Exception) { message = e.message; null }
    }
    LaunchedEffect(api) { check() }
    val u = update
    val newer = u?.isNewerThan(Updater.installedCode()) == true
    fun startUpdate(target: AppUpdate) {
        if (!Updater.canInstall(ctx)) {
            message = "'이 출처의 앱 설치 허용'을 켠 뒤 다시 눌러 주세요"
            Updater.openInstallPermission(ctx)
            return
        }
        scope.launch {
            message = null
            progress = 0f
            try {
                val file = Updater.download(ctx, api, target) { progress = it }
                Updater.install(ctx, file)
            } catch (e: Exception) {
                message = e.message ?: "업데이트 실패"
            }
            progress = null
        }
    }
    // Popup once per new version while the app runs; the banner stays for later.
    if (newer && u != null && !showWhenCurrent && popupShownFor != u.versionCode) {
        AlertDialog(
            onDismissRequest = { popupShownFor = u.versionCode },
            title = { Text("새 버전이 있습니다") },
            text = { Text("${u.versionName} (현재 ${Updater.installedName()})\n지금 업데이트할까요?") },
            confirmButton = { TextButton(onClick = { popupShownFor = u.versionCode; startUpdate(u) }) { Text("업데이트") } },
            dismissButton = { TextButton(onClick = { popupShownFor = u.versionCode }) { Text("나중에") } },
        )
    }
    if (!newer && !showWhenCurrent) return
    Card(colors = if (newer) CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer) else CardDefaults.cardColors()) {
        Column(Modifier.padding(16.dp).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            when {
                newer -> Text("새 버전 ${u?.versionName} (현재 ${Updater.installedName()})", fontWeight = FontWeight.Bold)
                u?.versionName != null -> Text("최신 버전입니다 (PC 빌드 ${u.versionName})")
                u != null -> Text("PC에 빌드된 앱이 아직 없습니다")
            }
            if (u?.building == true) Text("PC에서 새 버전을 빌드하는 중…", fontSize = 13.sp)
            u?.lastError?.let { Text(it, color = MaterialTheme.colorScheme.error, fontSize = 12.sp) }
            progress?.let { LinearProgressIndicator(progress = { it }, modifier = Modifier.fillMaxWidth()) }
            message?.let { Text(it, color = MaterialTheme.colorScheme.error, fontSize = 13.sp) }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (newer && u != null) Button(enabled = progress == null, onClick = { startUpdate(u) }) { Text("업데이트") }
                OutlinedButton(enabled = progress == null, onClick = { scope.launch { check() } }) { Text("업데이트 확인") }
            }
        }
    }
}

private fun formatDuration(s: Long): String {
    val h = s / 3600; val m = s % 3600 / 60; val sec = s % 60
    return if (h > 0) "${h}시간 ${m}분" else if (m > 0) "${m}분 ${sec}초" else "${sec}초"
}
