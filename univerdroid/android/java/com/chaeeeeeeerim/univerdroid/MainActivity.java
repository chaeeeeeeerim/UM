package com.chaeeeeeeerim.univerdroid;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Iterator;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** Univerdroid: WebView com o interpretador UM em JS + ponte Android
 *  (arquivos na pasta do app, rede, servidor localhost real, SAF). */
public class MainActivity extends Activity {
    private WebView web;
    private File raiz; // .../Android/data/com.chaeeeeeeerim.univerdroid/files/um
    private static final int REQ_ABRIR = 41;
    private static final int REQ_SALVAR = 42;
    private String tipoAbrir = "um";
    private String conteudoSalvar = "";

    // servidor localhost
    private ServerSocket servidorSocket;
    private Thread servidorThread;
    private final AtomicBoolean servidorLigado = new AtomicBoolean(false);
    private final AtomicInteger servidorPorta = new AtomicInteger(0);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        File externo = getExternalFilesDir(null);
        raiz = new File(externo != null ? externo : getFilesDir(), "um");
        for (String sub : new String[]{"programas", "bibliotecas", "bibliotecas/baixadas",
                "extensoes", "dados", "cache"})
            new File(raiz, sub).mkdirs();

        web = new WebView(this);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setAllowFileAccess(true);
        web.setWebViewClient(new WebViewClient());
        web.addJavascriptInterface(new Ponte(), "Android");
        setContentView(web);
        web.loadUrl("file:///android_asset/www/index.html");
    }

    @Override
    public void onBackPressed() {
        if (web != null && web.canGoBack()) web.goBack();
        else super.onBackPressed();
    }

    private File arquivoSeguro(String rel) {
        String limpo = rel.replace("\\", "/");
        while (limpo.startsWith("/")) limpo = limpo.substring(1);
        File f = new File(raiz, limpo);
        try {
            String canonRaiz = raiz.getCanonicalPath();
            String canon = f.getCanonicalPath();
            if (!canon.equals(canonRaiz) && !canon.startsWith(canonRaiz + File.separator))
                return new File(raiz, "dados/" + f.getName());
        } catch (Exception e) { /* usa f */ }
        return f;
    }

    private static String lerTudo(InputStream in) throws Exception {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buf = new byte[8192]; int n;
        while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
        return new String(out.toByteArray(), StandardCharsets.UTF_8);
    }

    private void js(String codigo) {
        runOnUiThread(() -> web.evaluateJavascript(codigo, null));
    }
    private static String jsTexto(String s) {
        return JSONObject.quote(s == null ? "" : s);
    }

    // ---------- SAF ----------
    @Override
    protected void onActivityResult(int req, int resultado, Intent dados) {
        super.onActivityResult(req, resultado, dados);
        if (resultado != RESULT_OK || dados == null || dados.getData() == null) return;
        Uri uri = dados.getData();
        if (req == REQ_ABRIR) {
            new Thread(() -> {
                try (InputStream in = getContentResolver().openInputStream(uri)) {
                    String conteudo = lerTudo(in);
                    String nome = nomeDoUri(uri);
                    js("window.__safAberto(" + jsTexto(nome) + "," + jsTexto(conteudo) + ","
                            + jsTexto(tipoAbrir) + ")");
                } catch (Exception e) {
                    runOnUiThread(() -> Toast.makeText(this,
                            "Nao consegui abrir: " + e.getMessage(), Toast.LENGTH_LONG).show());
                }
            }).start();
        } else if (req == REQ_SALVAR) {
            new Thread(() -> {
                try (OutputStream out = getContentResolver().openOutputStream(uri, "wt")) {
                    out.write(conteudoSalvar.getBytes(StandardCharsets.UTF_8));
                    runOnUiThread(() -> Toast.makeText(this, "Salvo.", Toast.LENGTH_SHORT).show());
                } catch (Exception e) {
                    runOnUiThread(() -> Toast.makeText(this,
                            "Nao consegui salvar: " + e.getMessage(), Toast.LENGTH_LONG).show());
                }
            }).start();
        }
    }

    private String nomeDoUri(Uri uri) {
        try (Cursor c = getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return c.getString(idx);
            }
        } catch (Exception e) { /* cai no caminho */ }
        String caminho = uri.getLastPathSegment();
        return caminho != null ? caminho.substring(caminho.lastIndexOf('/') + 1) : "programa.um";
    }

    // ---------- servidor localhost real ----------
    private synchronized boolean ligarServidor(int porta, JSONObject rotas, int visitas,
                                               String endereco, File pastaArquivos) {
        pararServidor();
        try {
            InetAddress addr = InetAddress.getByName(
                    endereco == null || endereco.isEmpty() ? "127.0.0.1" : endereco);
            servidorSocket = new ServerSocket(porta, 50, addr);
        } catch (Exception e) {
            return false;
        }
        servidorLigado.set(true);
        servidorPorta.set(porta);
        final AtomicInteger restantes = new AtomicInteger(visitas);
        servidorThread = new Thread(() -> {
            while (servidorLigado.get()) {
                try (Socket cliente = servidorSocket.accept()) {
                    atender(cliente, rotas, pastaArquivos);
                    if (visitas > 0 && restantes.decrementAndGet() <= 0) break;
                } catch (Exception e) {
                    if (!servidorLigado.get()) break;
                }
            }
            pararServidor();
        });
        servidorThread.setDaemon(true);
        servidorThread.start();
        return true;
    }

    private void atender(Socket cliente, JSONObject rotas, File pastaArquivos) throws Exception {
        BufferedReader leitor = new BufferedReader(
                new InputStreamReader(cliente.getInputStream(), StandardCharsets.UTF_8));
        String linha = leitor.readLine();
        if (linha == null) return;
        String[] partes = linha.split(" ");
        String metodo = partes.length > 0 ? partes[0] : "GET";
        String caminho = partes.length > 1 ? partes[1] : "/";
        int q = caminho.indexOf('?');
        if (q >= 0) caminho = caminho.substring(0, q);
        String cab;
        while ((cab = leitor.readLine()) != null && !cab.isEmpty()) { /* consome */ }

        int status = 200;
        String tipo = "text/html; charset=utf-8";
        byte[] corpo;
        if (pastaArquivos != null) {
            String rel = caminho.equals("/") ? "index.html" : caminho.substring(1);
            File f = new File(pastaArquivos, rel);
            String canonPasta = pastaArquivos.getCanonicalPath();
            if (!f.getCanonicalPath().startsWith(canonPasta) || !f.isFile()) {
                status = 404; tipo = "text/plain; charset=utf-8";
                corpo = "Nao encontrado.".getBytes(StandardCharsets.UTF_8);
            } else {
                tipo = tipoConteudo(f.getName());
                try (InputStream in = new FileInputStream(f)) {
                    ByteArrayOutputStream out = new ByteArrayOutputStream();
                    byte[] buf = new byte[8192]; int n;
                    while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
                    corpo = out.toByteArray();
                }
            }
        } else {
            JSONObject rota = rotas.optJSONObject(caminho);
            if (rota == null) {
                status = 404; tipo = "text/plain; charset=utf-8";
                corpo = "Rota nao encontrada na UM.".getBytes(StandardCharsets.UTF_8);
            } else {
                tipo = rota.optString("tipo", tipo);
                corpo = rota.optString("corpo", "").getBytes(StandardCharsets.UTF_8);
            }
        }
        OutputStream out = cliente.getOutputStream();
        String cabecalho = "HTTP/1.1 " + status + (status == 200 ? " OK" : " Not Found") + "\r\n"
                + "Content-Type: " + tipo + "\r\n"
                + "Content-Length: " + corpo.length + "\r\n"
                + "Connection: close\r\n\r\n";
        out.write(cabecalho.getBytes(StandardCharsets.UTF_8));
        if (!metodo.equals("HEAD")) out.write(corpo);
        out.flush();
    }

    private String tipoConteudo(String nome) {
        String n = nome.toLowerCase();
        if (n.endsWith(".html")) return "text/html; charset=utf-8";
        if (n.endsWith(".css")) return "text/css; charset=utf-8";
        if (n.endsWith(".js")) return "text/javascript; charset=utf-8";
        if (n.endsWith(".json")) return "application/json; charset=utf-8";
        if (n.endsWith(".png")) return "image/png";
        if (n.endsWith(".jpg") || n.endsWith(".jpeg")) return "image/jpeg";
        if (n.endsWith(".svg")) return "image/svg+xml";
        return "text/plain; charset=utf-8";
    }

    private synchronized void pararServidor() {
        servidorLigado.set(false);
        servidorPorta.set(0);
        if (servidorSocket != null) {
            try { servidorSocket.close(); } catch (Exception e) { /* ja fechado */ }
            servidorSocket = null;
        }
    }

    // ---------- ponte JS ----------
    public class Ponte {
        @JavascriptInterface
        public String info() {
            JSONObject o = new JSONObject();
            try {
                o.put("pasta", raiz.getAbsolutePath());
                o.put("versaoApp", "1.0.1");
            } catch (Exception e) { /* vazio */ }
            return o.toString();
        }

        @JavascriptInterface
        public String listar(String pasta) {
            JSONArray arr = new JSONArray();
            File[] arquivos = arquivoSeguro(pasta).listFiles();
            if (arquivos != null) {
                java.util.Arrays.sort(arquivos, (a, b) -> a.getName().compareTo(b.getName()));
                for (File f : arquivos) {
                    JSONObject o = new JSONObject();
                    try {
                        o.put("nome", f.getName());
                        o.put("pasta", f.isDirectory());
                        o.put("tamanho", f.length());
                    } catch (Exception e) { /* pula */ }
                    arr.put(o);
                }
            }
            return arr.toString();
        }

        @JavascriptInterface
        public String ler(String rel) {
            JSONObject o = new JSONObject();
            try {
                File f = arquivoSeguro(rel);
                if (f.isFile()) {
                    try (InputStream in = new FileInputStream(f)) {
                        o.put("ok", true);
                        o.put("conteudo", lerTudo(in));
                    }
                } else o.put("ok", false);
            } catch (Exception e) {
                try { o.put("ok", false); } catch (Exception e2) { /* vazio */ }
            }
            return o.toString();
        }

        @JavascriptInterface
        public boolean escrever(String rel, String conteudo) {
            try {
                File f = arquivoSeguro(rel);
                if (f.getParentFile() != null) f.getParentFile().mkdirs();
                try (OutputStream out = new FileOutputStream(f)) {
                    out.write(conteudo.getBytes(StandardCharsets.UTF_8));
                }
                return true;
            } catch (Exception e) { return false; }
        }

        @JavascriptInterface
        public boolean existe(String rel) { return arquivoSeguro(rel).isFile(); }

        @JavascriptInterface
        public boolean apagar(String rel) { return arquivoSeguro(rel).delete(); }

        @JavascriptInterface
        public boolean renomear(String rel, String novoNome) {
            File f = arquivoSeguro(rel);
            return f.renameTo(new File(f.getParentFile(), new File(novoNome).getName()));
        }

        @JavascriptInterface
        public String sha256(String texto) {
            try {
                MessageDigest md = MessageDigest.getInstance("SHA-256");
                byte[] hash = md.digest(texto.getBytes(StandardCharsets.UTF_8));
                StringBuilder sb = new StringBuilder();
                for (byte b : hash) sb.append(String.format("%02x", b));
                return sb.toString();
            } catch (Exception e) { return ""; }
        }

        @JavascriptInterface
        public String http(String metodo, String url, String corpo, String cabecalhosJson) {
            JSONObject o = new JSONObject();
            HttpURLConnection conn = null;
            try {
                conn = (HttpURLConnection) new URL(url).openConnection();
                conn.setRequestMethod(metodo);
                conn.setConnectTimeout(15000);
                conn.setReadTimeout(30000);
                conn.setRequestProperty("User-Agent", "Univerdroid/1.0.1 (UM)");
                if (cabecalhosJson != null && !cabecalhosJson.isEmpty()) {
                    JSONObject cab = new JSONObject(cabecalhosJson);
                    Iterator<String> chaves = cab.keys();
                    while (chaves.hasNext()) {
                        String k = chaves.next();
                        conn.setRequestProperty(k, cab.optString(k));
                    }
                }
                if (corpo != null && !corpo.isEmpty()
                        && !metodo.equals("GET") && !metodo.equals("HEAD")) {
                    conn.setDoOutput(true);
                    try (OutputStream out = conn.getOutputStream()) {
                        out.write(corpo.getBytes(StandardCharsets.UTF_8));
                    }
                }
                int status = conn.getResponseCode();
                InputStream in = status >= 400 ? conn.getErrorStream() : conn.getInputStream();
                o.put("status", status);
                o.put("corpo", in != null ? lerTudo(in) : "");
            } catch (Exception e) {
                try { o.put("erro", e.getMessage() != null ? e.getMessage() : "erro de rede"); }
                catch (Exception e2) { /* vazio */ }
            } finally {
                if (conn != null) conn.disconnect();
            }
            return o.toString();
        }

        @JavascriptInterface
        public String baixarWheelPy(String url) {
            JSONObject o = new JSONObject();
            try {
                HttpURLConnection conn = (HttpURLConnection) new URL(url).openConnection();
                conn.setConnectTimeout(15000);
                conn.setReadTimeout(60000);
                conn.setRequestProperty("User-Agent", "Univerdroid/1.0.1 (UM)");
                JSONObject arquivos = new JSONObject();
                int total = 0;
                try (ZipInputStream zip = new ZipInputStream(conn.getInputStream())) {
                    ZipEntry entrada;
                    while ((entrada = zip.getNextEntry()) != null) {
                        String nome = entrada.getName();
                        if (entrada.isDirectory() || !nome.endsWith(".py")) continue;
                        if (nome.contains(".dist-info/")) continue;
                        String conteudo = lerTudo(zip);
                        if (conteudo.length() > 512 * 1024) continue;
                        arquivos.put(nome, conteudo);
                        if (++total >= 40) break;
                    }
                }
                o.put("ok", total > 0);
                o.put("arquivos", arquivos);
                if (total == 0) o.put("erro", "O wheel nao tinha arquivos .py.");
            } catch (Exception e) {
                try {
                    o.put("ok", false);
                    o.put("erro", e.getMessage() != null ? e.getMessage() : "erro ao baixar o wheel");
                } catch (Exception e2) { /* vazio */ }
            }
            return o.toString();
        }

        @JavascriptInterface
        public boolean servidorLigar(int porta, String rotasJson, int visitas, String endereco) {
            try {
                return ligarServidor(porta, new JSONObject(rotasJson), visitas, endereco, null);
            } catch (Exception e) { return false; }
        }

        @JavascriptInterface
        public boolean servidorArquivos(int porta, String pasta, int visitas) {
            return ligarServidor(porta, new JSONObject(), visitas, "127.0.0.1",
                    arquivoSeguro(pasta));
        }

        @JavascriptInterface
        public void servidorParar() { pararServidor(); }

        @JavascriptInterface
        public String servidorEstado() {
            JSONObject o = new JSONObject();
            try {
                o.put("ligado", servidorLigado.get());
                o.put("porta", servidorPorta.get());
            } catch (Exception e) { /* vazio */ }
            return o.toString();
        }

        @JavascriptInterface
        public String token(String nome) {
            SharedPreferences prefs = getSharedPreferences("tokens", MODE_PRIVATE);
            return prefs.getString(nome, "");
        }

        @JavascriptInterface
        public void guardarToken(String nome, String valor) {
            getSharedPreferences("tokens", MODE_PRIVATE).edit()
                    .putString(nome, valor).apply();
        }

        @JavascriptInterface
        public void abrirArquivoSistema(String tipo) {
            tipoAbrir = tipo;
            runOnUiThread(() -> {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("*/*");
                startActivityForResult(intent, REQ_ABRIR);
            });
        }

        @JavascriptInterface
        public void salvarArquivoSistema(String nomeSugerido, String conteudo) {
            conteudoSalvar = conteudo;
            runOnUiThread(() -> {
                Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("text/plain");
                intent.putExtra(Intent.EXTRA_TITLE, nomeSugerido);
                startActivityForResult(intent, REQ_SALVAR);
            });
        }

        @JavascriptInterface
        public void baixarEInstalarApk(String url) {
            new Thread(() -> {
                try {
                    File destino = new File(getCacheDir(), "univerdroid-novo.apk");
                    HttpURLConnection conn = (HttpURLConnection) new URL(url).openConnection();
                    conn.setConnectTimeout(15000);
                    conn.setReadTimeout(120000);
                    try (InputStream in = conn.getInputStream();
                         OutputStream out = new FileOutputStream(destino)) {
                        byte[] buf = new byte[16384]; int n;
                        while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
                    }
                    Uri uri = Uri.parse("content://com.chaeeeeeeerim.univerdroid.apk/"
                            + destino.getName());
                    Intent intent = new Intent(Intent.ACTION_VIEW);
                    intent.setDataAndType(uri, "application/vnd.android.package-archive");
                    intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION
                            | Intent.FLAG_ACTIVITY_NEW_TASK);
                    startActivity(intent);
                } catch (Exception e) {
                    runOnUiThread(() -> Toast.makeText(MainActivity.this,
                            "Nao consegui baixar o APK: " + e.getMessage(),
                            Toast.LENGTH_LONG).show());
                }
            }).start();
        }
    }
}
