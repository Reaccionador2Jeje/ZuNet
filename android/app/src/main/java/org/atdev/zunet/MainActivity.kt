package org.atdev.zunet

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.content.SharedPreferences
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.view.View
import android.view.WindowInsets
import android.view.inputmethod.EditorInfo
import android.webkit.*
import android.widget.*
import java.io.ByteArrayInputStream
import java.util.concurrent.Semaphore
import java.util.concurrent.TimeUnit

class MainActivity : Activity() {
    private lateinit var browser: WebView
    private lateinit var address: EditText
    private lateinit var status: TextView
    private lateinit var progress: ProgressBar
    private lateinit var prefs: SharedPreferences
    private lateinit var keyPath: String
    private val slots = Semaphore(3)
    private val suffix = ".zunet.invalid"
    private val home = "https://home.zunet.invalid/"
    private val namePattern = Regex("[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\\.zu")
    private val navy = Color.rgb(36,75,120)

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        prefs = getSharedPreferences("navigator", MODE_PRIVATE)
        keyPath = filesDir.resolve("identity.key").absolutePath
        val layout = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(Color.WHITE) }
        layout.setOnApplyWindowInsetsListener { v, i ->
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                val b = i.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                v.setPadding(b.left,b.top,b.right,b.bottom)
            } else {
                @Suppress("DEPRECATION")
                v.setPadding(i.systemWindowInsetLeft,i.systemWindowInsetTop,i.systemWindowInsetRight,i.systemWindowInsetBottom)
            }
            i
        }
        val heading = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setBackgroundColor(navy); gravity = android.view.Gravity.CENTER_VERTICAL }
        heading.addView(TextView(this).apply { text = "ZuNet Navigator"; setTextColor(Color.WHITE); textSize=20f; setPadding(dp(12),dp(10),0,dp(10)) }, LinearLayout.LayoutParams(0,-2,1f))
        heading.addView(Button(this).apply { text="Menu"; setOnClickListener { menu(this) }; contentDescription="Browser menu" })
        layout.addView(heading)
        val nav = LinearLayout(this).apply { orientation=LinearLayout.HORIZONTAL; setBackgroundColor(Color.rgb(232,235,240)) }
        fun button(label: String, description: String, action: () -> Unit) {
            nav.addView(Button(this).apply { text=label; contentDescription=description; minWidth=0; minimumWidth=0; setPadding(dp(8),0,dp(8),0); setOnClickListener { action() } },LinearLayout.LayoutParams(0,dp(48),1f))
        }
        button("‹","Back"){ if(browser.canGoBack()) browser.goBack() }
        button("›","Forward"){ if(browser.canGoForward()) browser.goForward() }
        button("Home","Home"){browser.loadUrl(home)}
        button("Reload","Reload"){browser.reload()}
        layout.addView(nav)
        val input = LinearLayout(this).apply { orientation=LinearLayout.HORIZONTAL; setPadding(dp(6),0,dp(6),0); gravity=android.view.Gravity.CENTER_VERTICAL }
        address=EditText(this).apply { hint="zu://site.zu"; setSingleLine(); inputType=android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_URI; imeOptions=EditorInfo.IME_ACTION_GO }
        address.setOnEditorActionListener { _, action, _ -> if(action==EditorInfo.IME_ACTION_GO){go(address.text.toString());true}else false }
        input.addView(address,LinearLayout.LayoutParams(0,dp(52),1f))
        input.addView(Button(this).apply {text="Go";setOnClickListener{go(address.text.toString())}})
        layout.addView(input)
        progress=ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal).apply{max=100;visibility=View.GONE}
        layout.addView(progress,LinearLayout.LayoutParams(-1,dp(3)))
        browser=WebView(this)
        browser.settings.apply {
            javaScriptEnabled=false
            domStorageEnabled=false
            allowFileAccess=false
            allowContentAccess=false
            mixedContentMode=WebSettings.MIXED_CONTENT_NEVER_ALLOW
            setSupportMultipleWindows(false)
            javaScriptCanOpenWindowsAutomatically=false
            cacheMode=WebSettings.LOAD_NO_CACHE
            builtInZoomControls=true
            displayZoomControls=false
            useWideViewPort=true
            loadWithOverviewMode=true
            mediaPlaybackRequiresUserGesture=true
        }
        CookieManager.getInstance().setAcceptCookie(false)
        browser.webViewClient=object: WebViewClient(){
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val u=request.url
                if(u.scheme=="zu"){go(u.toString());return true}
                if(isInternal(u))return false
                status.text="External addresses are blocked"
                return true
            }
            override fun shouldInterceptRequest(view:WebView,request:WebResourceRequest):WebResourceResponse {
                if(request.method!="GET") return errorPage(405,"Only GET is supported")
                return retrieve(request.url)
            }
            override fun onPageStarted(view:WebView,url:String,icon:android.graphics.Bitmap?){
                address.setText(displayUrl(Uri.parse(url)));status.text="Loading…"
            }
            override fun onPageFinished(view:WebView,url:String){
                status.text=if(url==home) "Ready · Local home" else "ZuNet · ZNP v2"
            }
        }
        browser.webChromeClient=object:WebChromeClient(){
            override fun onProgressChanged(view:WebView,value:Int){progress.progress=value;progress.visibility=if(value==100)View.GONE else View.VISIBLE}
        }
        layout.addView(browser,LinearLayout.LayoutParams(-1,0,1f))
        status=TextView(this).apply {text="Ready";textSize=12f;setPadding(dp(8),dp(5),dp(8),dp(5));setBackgroundColor(Color.rgb(232,235,240))}
        layout.addView(status)
        setContentView(layout)
        if(state==null || browser.restoreState(state)==null) {
            if(intent?.data?.scheme=="zu")go(intent.data.toString()) else browser.loadUrl(home)
        }
    }
    override fun onNewIntent(intent:Intent){super.onNewIntent(intent);setIntent(intent);intent.data?.let{if(it.scheme=="zu")go(it.toString())}}
    override fun onSaveInstanceState(out:Bundle){browser.saveState(out);super.onSaveInstanceState(out)}
    override fun onDestroy(){browser.stopLoading();browser.destroy();super.onDestroy()}
    @Deprecated("Deprecated in Android") override fun onBackPressed(){if(browser.canGoBack())browser.goBack()else super.onBackPressed()}
    private fun dp(n:Int)=(n*resources.displayMetrics.density+0.5f).toInt()
    private fun isInternal(u:Uri):Boolean = u.scheme=="https" && u.userInfo==null && u.port==-1 && (u.host=="home.zunet.invalid" || u.host?.removeSuffix(suffix)?.let{u.host!!.endsWith(suffix)&&namePattern.matches(it)}==true)
    private fun displayUrl(u:Uri):String {
        if(u.host=="home.zunet.invalid")return ""
        return "zu://"+(u.host?.removeSuffix(suffix)?:"")+(u.encodedPath?:"/")+(u.encodedQuery?.let{"?"+it}?:"")+(u.encodedFragment?.let{"#"+it}?:"")
    }
    private fun go(raw:String) {
        val value=raw.trim()
        val u=Uri.parse(if(value.startsWith("zu://"))value else "zu://"+value)
        val name=u.host
        if(u.scheme!="zu"||name==null||!namePattern.matches(name)||u.userInfo!=null||u.port!=-1||u.encodedQuery!=null){
            status.text="Enter a valid zu://name.zu address (no query)";return
        }
        if(!prefs.contains("alias:$name")){editSite(name,value);return}
        val target=u.buildUpon().scheme("https").encodedAuthority(name+suffix).build()
        browser.loadUrl(target.toString())
        (getSystemService(INPUT_METHOD_SERVICE) as android.view.inputmethod.InputMethodManager).hideSoftInputFromWindow(address.windowToken,0)
        address.clearFocus()
    }
    private fun retrieve(u:Uri):WebResourceResponse {
        if(!isInternal(u))return errorPage(403,"Outside ZuNet")
        val host=u.host!!
        if(host=="home.zunet.invalid") {
            if(u.path!="/" && !u.path.isNullOrEmpty())return errorPage(404,"Not found")
            val names=prefs.all.keys.filter{it.startsWith("alias:")}.map{it.removePrefix("alias:")}.filter{namePattern.matches(it)}.sorted()
            val links=names.joinToString(""){"<li><a href='https://"+it+suffix+"/'>"+it+"</a></li>"}
            return html(200,"OK","<h1>Welcome to ZuNet</h1><p>An independent network by AtDev.</p><h2>Registered sites</h2>"+(if(links.isEmpty())"<p>Choose Menu → Add site to connect to your first node.</p>" else "<ul>"+links+"</ul>"))
        }
        val name=host.removeSuffix(suffix)
        val peer=prefs.getString("alias:$name",null)?:return errorPage(404,"Unknown local name")
        val path=u.path?: "/"
        if(u.encodedQuery!=null)return errorPage(400,"Queries are not supported by ZNP v2")
        var acquired=false
        try{
            acquired=slots.tryAcquire(2,TimeUnit.SECONDS)
            if(!acquired)return errorPage(503,"Too many simultaneous requests")
            val data=NativeCore.fetch(keyPath,peer,path)
            val type=when {
                path.endsWith("/")||path.isEmpty()||path.endsWith(".html",true)||path.endsWith(".htm",true)->"text/html"
                path.endsWith(".css",true)->"text/css"
                path.endsWith(".png",true)->"image/png"
                path.endsWith(".jpg",true)||path.endsWith(".jpeg",true)->"image/jpeg"
                path.endsWith(".webp",true)->"image/webp"
                path.endsWith(".gif",true)->"image/gif"
                path.endsWith(".json",true)->"application/json"
                else->"text/plain"
            }
            return response(type,200,"OK",data)
        }catch(e:Exception){return errorPage(502,e.message?:"Network error")}
        catch(e:LinkageError){return errorPage(503,"Native Rust library unavailable")}
        finally{if(acquired)slots.release()}
    }
    private fun response(mime:String,code:Int,reason:String,body:ByteArray)=WebResourceResponse(mime,if(mime.startsWith("image/"))null else "UTF-8",code,reason,mapOf("Cache-Control" to "no-store","Content-Security-Policy" to "default-src 'none'; img-src 'self'; style-src 'self' 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-src 'none'; connect-src 'none'","X-Content-Type-Options" to "nosniff"),ByteArrayInputStream(body))
    private fun html(code:Int,reason:String,body:String)=response("text/html",code,reason,("<!doctype html><meta name='viewport' content='width=device-width,initial-scale=1'><style>body{font:16px sans-serif;margin:24px;color:#26384c}h1{color:#244b78}li{padding:8px}</style>"+body).toByteArray())
    private fun errorPage(code:Int,message:String)=html(code,"ZuNet error","<h1>Unable to load page</h1><p>"+android.text.TextUtils.htmlEncode(message)+"</p>")
    private fun editSite(initial:String="",destination:String?=null){
        val panel=LinearLayout(this).apply{orientation=LinearLayout.VERTICAL;setPadding(dp(20),dp(8),dp(20),dp(8))}
        val name=EditText(this).apply{hint="atdev.zu";setSingleLine();setText(initial)}
        val peer=EditText(this).apply{hint="/ip4/192.168.1.2/udp/7070/quic-v1/p2p/…";setText(prefs.getString("alias:$initial",""))}
        panel.addView(TextView(this).apply{text="Local domain"});panel.addView(name)
        panel.addView(TextView(this).apply{text="Trusted node multiaddress (including PeerID)"});panel.addView(peer)
        val dialog=AlertDialog.Builder(this).setTitle("Add or edit site").setView(panel).setNegativeButton("Cancel",null).setPositiveButton("Save",null).create()
        dialog.setOnShowListener{dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener{
            val n=name.text.toString().trim();val p=peer.text.toString().trim()
            if(!namePattern.matches(n)){name.error="Invalid .zu name";return@setOnClickListener}
            if(!(p.startsWith("/ip4/")||p.startsWith("/ip6/"))||!p.contains("/quic-v1/p2p/")||p.length>512){peer.error="Use the full QUIC multiaddress";return@setOnClickListener}
            val endpoint = try {
                String(NativeCore.validateEndpoint(p), Charsets.UTF_8)
            } catch(e:Exception) {
                peer.error=e.message ?: "Invalid node address"
                return@setOnClickListener
            } catch(e:LinkageError) {
                peer.error="Native library unavailable"
                return@setOnClickListener
            }
            prefs.edit().putString("alias:$n",endpoint).apply();dialog.dismiss()
            if(destination!=null)go(destination)else go("zu://$n")
        }}
        dialog.show()
    }
    private fun menu(anchor:View){
        val menu=PopupMenu(this,anchor)
        listOf("Add site","Manage sites","Copy address","Stop loading","Bookmark page","Bookmarks","My identity","Clear history").forEach{menu.menu.add(it)}
        menu.setOnMenuItemClickListener{item->
            when(item.title.toString()){
                "Add site"->editSite()
                "Manage sites"->manageSites()
                "Copy address"->{val url=address.text.toString();if(url.startsWith("zu://")){(getSystemService(CLIPBOARD_SERVICE) as android.content.ClipboardManager).setPrimaryClip(android.content.ClipData.newPlainText("ZuNet address",url));status.text="Address copied"}}
                "Stop loading"->{browser.stopLoading();status.text="Loading stopped"}
                "Bookmark page"->{val u=address.text.toString();if(u.startsWith("zu://")){prefs.edit().putStringSet("bookmarks",(prefs.getStringSet("bookmarks",emptySet())?:emptySet()).toSet()+u).apply();status.text="Bookmark saved"}}
                "Bookmarks"->{val entries=(prefs.getStringSet("bookmarks",emptySet())?:emptySet()).sorted().toTypedArray();AlertDialog.Builder(this).setTitle("Bookmarks").setItems(entries){_,i->go(entries[i])}.setNeutralButton("Clear"){_,_->prefs.edit().remove("bookmarks").apply()}.setNegativeButton("Close",null).show()}
                "My identity"->{Thread{val result=try{String(NativeCore.identity(keyPath),Charsets.UTF_8)}catch(e:Exception){e.message?:"Unavailable"}catch(e:LinkageError){"Native library unavailable"};runOnUiThread{if(!isFinishing&&!isDestroyed)AlertDialog.Builder(this).setTitle("My PeerID").setMessage(result).setPositiveButton("Copy"){_,_->(getSystemService(CLIPBOARD_SERVICE) as android.content.ClipboardManager).setPrimaryClip(android.content.ClipData.newPlainText("PeerID",result))}.setNegativeButton("Close",null).show()}}.start()}
                "Clear history"->{browser.clearHistory();browser.clearCache(true);status.text="History cleared"}
            }
            true
        };menu.show()
    }
    private fun manageSites(){
        val names=prefs.all.keys.filter{it.startsWith("alias:")}.map{it.removePrefix("alias:")}.sorted().toTypedArray()
        AlertDialog.Builder(this).setTitle("Registered sites").setItems(names){_,i->
            val name=names[i];AlertDialog.Builder(this).setTitle(name).setItems(arrayOf("Open","Edit","Remove")){_,action->when(action){0->go("zu://$name");1->editSite(name);2->{prefs.edit().remove("alias:$name").apply();browser.loadUrl(home)}}}.show()
        }.setPositiveButton("Add"){_,_->editSite()}.setNegativeButton("Close",null).show()
    }
}
