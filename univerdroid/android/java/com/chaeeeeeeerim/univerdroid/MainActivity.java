package com.chaeeeeeeerim.univerdroid;

import android.app.Activity;
import android.content.ClipData;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.Cursor;
import android.graphics.Rect;
import android.media.Image;
import android.media.MediaCodec;
import android.media.MediaCodecInfo;
import android.media.MediaFormat;
import android.media.MediaMuxer;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.util.Base64;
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
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HashMap;
import java.util.Iterator;
import java.util.Map;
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
    protected void onDestroy() {
        synchronized (videoLock) {
            for (SessaoVideo sessao : videoSessoes.values())
                limparSessaoVideo(sessao, true);
            videoSessoes.clear();
        }
        pararServidor();
        super.onDestroy();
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

    // ---------- video: MP4 H.264 real (MediaCodec + MediaMuxer) ----------
    // O JS desenha os quadros RGBA e entrega em base64; aqui cada quadro
    // vira YUV420 (I420 ou NV12, conforme o formato que o codificador do
    // aparelho aceita, lido dos planos do Image de entrada) e entra no
    // MediaCodec AVC; a saida vai para o MediaMuxer num arquivo
    // temporario no cache, movido para programas/ ao salvar.
    private static class SessaoVideo {
        String id;
        int largura, altura, fps, formatoCor, quadros = 0, trilha = -1;
        MediaCodec codec;
        MediaMuxer muxer;
        File temporario;
        boolean muxerIniciado = false, encerrada = false;
    }
    private final Map<String, SessaoVideo> videoSessoes = new HashMap<>();
    private final Object videoLock = new Object();

    private static String jsonErro(String mensagem) {
        JSONObject o = new JSONObject();
        try { o.put("ok", false); o.put("erro", mensagem); }
        catch (Exception e) { /* vazio */ }
        return o.toString();
    }
    private static String jsonOk() {
        JSONObject o = new JSONObject();
        try { o.put("ok", true); } catch (Exception e) { /* vazio */ }
        return o.toString();
    }

    private void limparSessaoVideo(SessaoVideo sessao, boolean apagarTemporario) {
        if (sessao == null || sessao.encerrada) return;
        sessao.encerrada = true;
        if (sessao.codec != null) {
            try { sessao.codec.stop(); } catch (Exception e) { /* ja parado */ }
            try { sessao.codec.release(); } catch (Exception e) { /* idem */ }
            sessao.codec = null;
        }
        if (sessao.muxer != null) {
            if (sessao.muxerIniciado) {
                try { sessao.muxer.stop(); } catch (Exception e) { /* sem amostras */ }
            }
            try { sessao.muxer.release(); } catch (Exception e) { /* idem */ }
            sessao.muxer = null;
        }
        if (apagarTemporario && sessao.temporario != null)
            sessao.temporario.delete();
    }

    private int escolherFormatoCor(MediaCodec codec) {
        try {
            int[] formatos = codec.getCodecInfo()
                    .getCapabilitiesForType(MediaFormat.MIMETYPE_VIDEO_AVC)
                    .colorFormats;
            int[] preferencia = {
                    MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible,
                    MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420SemiPlanar,
                    MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Planar};
            for (int preferido : preferencia)
                for (int formato : formatos)
                    if (formato == preferido) return formato;
        } catch (Exception e) { /* cai no flexivel */ }
        return MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible;
    }

    private String videoIniciarInterno(String id, int largura, int altura, int fps) {
        synchronized (videoLock) {
            if (id == null || id.isEmpty())
                return jsonErro("Video sem identificador interno.");
            if (largura < 16 || largura > 1280 || altura < 16 || altura > 1280
                    || largura % 2 != 0 || altura % 2 != 0)
                return jsonErro("O tamanho do video precisa ser par, entre 16 e 1280.");
            if (fps < 1 || fps > 60)
                return jsonErro("O fps do video precisa ficar entre 1 e 60.");
            limparSessaoVideo(videoSessoes.remove(id), true);
            SessaoVideo sessao = new SessaoVideo();
            sessao.id = id; sessao.largura = largura;
            sessao.altura = altura; sessao.fps = fps;
            try {
                sessao.codec = MediaCodec.createEncoderByType(
                        MediaFormat.MIMETYPE_VIDEO_AVC);
                sessao.formatoCor = escolherFormatoCor(sessao.codec);
                MediaFormat formato = MediaFormat.createVideoFormat(
                        MediaFormat.MIMETYPE_VIDEO_AVC, largura, altura);
                long bitrate = (long) largura * altura * fps * 25 / 100;
                bitrate = Math.max(500_000L, Math.min(16_000_000L, bitrate));
                formato.setInteger(MediaFormat.KEY_COLOR_FORMAT, sessao.formatoCor);
                formato.setInteger(MediaFormat.KEY_BIT_RATE, (int) bitrate);
                formato.setInteger(MediaFormat.KEY_FRAME_RATE, fps);
                formato.setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 2);
                sessao.codec.configure(formato, null, null,
                        MediaCodec.CONFIGURE_FLAG_ENCODE);
                sessao.temporario = new File(getCacheDir(),
                        "video-" + id.replaceAll("[^A-Za-z0-9_-]", "_")
                                + "-" + System.currentTimeMillis() + ".mp4");
                sessao.muxer = new MediaMuxer(sessao.temporario.getAbsolutePath(),
                        MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4);
                sessao.codec.start();
                videoSessoes.put(id, sessao);
                return jsonOk();
            } catch (Exception e) {
                limparSessaoVideo(sessao, true);
                return jsonErro("Nao consegui comecar a codificar o video H.264 "
                        + "neste aparelho: " + e.getMessage());
            }
        }
    }

    // BT.601 faixa limitada, matematica inteira
    private static int clamp255(int v) { return v < 0 ? 0 : Math.min(255, v); }
    private static int yDe(int r, int g, int b) {
        return clamp255(((66 * r + 129 * g + 25 * b + 128) >> 8) + 16);
    }
    private static int uDe(int r, int g, int b) {
        return clamp255(((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128);
    }
    private static int vDe(int r, int g, int b) {
        return clamp255(((112 * r - 94 * g - 18 * b + 128) >> 8) + 128);
    }

    private void preencherImagem(SessaoVideo sessao, Image imagem, byte[] rgba) {
        int largura = sessao.largura, altura = sessao.altura;
        Image.Plane[] planos = imagem.getPlanes();
        Rect corte = imagem.getCropRect();
        int corteX = corte != null ? corte.left : 0;
        int corteY = corte != null ? corte.top : 0;
        ByteBuffer planoY = planos[0].getBuffer();
        int passoLinhaY = planos[0].getRowStride();
        int passoPixelY = planos[0].getPixelStride();
        for (int y = 0; y < altura; y++) {
            int baseRgba = y * largura * 4;
            int baseY = (y + corteY) * passoLinhaY + corteX * passoPixelY;
            for (int x = 0; x < largura; x++) {
                int i = baseRgba + x * 4;
                planoY.put(baseY + x * passoPixelY,
                        (byte) yDe(rgba[i] & 0xFF, rgba[i + 1] & 0xFF, rgba[i + 2] & 0xFF));
            }
        }
        // croma: media do bloco 2x2; planos U/V podem ser entrelacados
        // (NV12, pixelStride 2) ou separados (I420, pixelStride 1)
        for (int plano = 1; plano <= 2; plano++) {
            ByteBuffer buffer = planos[plano].getBuffer();
            int passoLinha = planos[plano].getRowStride();
            int passoPixel = planos[plano].getPixelStride();
            for (int cy = 0; cy < altura / 2; cy++) {
                int base = (cy + corteY / 2) * passoLinha + (corteX / 2) * passoPixel;
                for (int cx = 0; cx < largura / 2; cx++) {
                    int r = 0, g = 0, b = 0;
                    for (int dy = 0; dy < 2; dy++)
                        for (int dx = 0; dx < 2; dx++) {
                            int i = ((cy * 2 + dy) * largura + cx * 2 + dx) * 4;
                            r += rgba[i] & 0xFF; g += rgba[i + 1] & 0xFF;
                            b += rgba[i + 2] & 0xFF;
                        }
                    r /= 4; g /= 4; b /= 4;
                    buffer.put(base + cx * passoPixel,
                            (byte) (plano == 1 ? uDe(r, g, b) : vDe(r, g, b)));
                }
            }
        }
    }

    // alternativa se o aparelho nao der Image de entrada: buffer cru
    private int preencherBuffer(SessaoVideo sessao, ByteBuffer buffer, byte[] rgba) {
        int largura = sessao.largura, altura = sessao.altura;
        boolean semiPlanar = sessao.formatoCor
                == MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420SemiPlanar
                || sessao.formatoCor
                == MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible;
        buffer.clear();
        for (int y = 0; y < altura; y++)
            for (int x = 0; x < largura; x++) {
                int i = (y * largura + x) * 4;
                buffer.put((byte) yDe(rgba[i] & 0xFF, rgba[i + 1] & 0xFF,
                        rgba[i + 2] & 0xFF));
            }
        if (semiPlanar) { // NV12: U e V entrelacados
            for (int cy = 0; cy < altura / 2; cy++)
                for (int cx = 0; cx < largura / 2; cx++) {
                    int i = (cy * 2 * largura + cx * 2) * 4;
                    int r = rgba[i] & 0xFF, g = rgba[i + 1] & 0xFF, b = rgba[i + 2] & 0xFF;
                    buffer.put((byte) uDe(r, g, b));
                    buffer.put((byte) vDe(r, g, b));
                }
        } else { // I420: plano U inteiro, depois plano V
            for (int plano = 0; plano < 2; plano++)
                for (int cy = 0; cy < altura / 2; cy++)
                    for (int cx = 0; cx < largura / 2; cx++) {
                        int i = (cy * 2 * largura + cx * 2) * 4;
                        int r = rgba[i] & 0xFF, g = rgba[i + 1] & 0xFF,
                                b = rgba[i + 2] & 0xFF;
                        buffer.put((byte) (plano == 0 ? uDe(r, g, b) : vDe(r, g, b)));
                    }
        }
        return largura * altura * 3 / 2;
    }

    // drena a saida do codificador para o muxer; devolve true no fim (EOS)
    private boolean drenarVideo(SessaoVideo sessao, boolean esperar)
            throws Exception {
        MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
        for (;;) {
            int indice = sessao.codec.dequeueOutputBuffer(info,
                    esperar ? 10_000 : 0);
            if (indice == MediaCodec.INFO_TRY_AGAIN_LATER) return false;
            if (indice == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) {
                if (sessao.trilha < 0) {
                    sessao.trilha = sessao.muxer.addTrack(
                            sessao.codec.getOutputFormat());
                    sessao.muxer.start();
                    sessao.muxerIniciado = true;
                }
                continue;
            }
            if (indice < 0) continue; // INFO_OUTPUT_BUFFERS_CHANGED e afins
            ByteBuffer saida = sessao.codec.getOutputBuffer(indice);
            boolean fim = (info.flags & MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0;
            if (saida != null && info.size > 0
                    && (info.flags & MediaCodec.BUFFER_FLAG_CODEC_CONFIG) == 0) {
                if (!sessao.muxerIniciado)
                    throw new IllegalStateException(
                            "o codificador mandou quadro antes do formato");
                saida.position(info.offset);
                saida.limit(info.offset + info.size);
                sessao.muxer.writeSampleData(sessao.trilha, saida, info);
            }
            sessao.codec.releaseOutputBuffer(indice, false);
            if (fim) return true;
            if (!esperar) {
                // sem espera, continua ate esvaziar o que ja saiu
                continue;
            }
        }
    }

    private String videoQuadroInterno(String id, String rgbaBase64) {
        synchronized (videoLock) {
            SessaoVideo sessao = videoSessoes.get(id);
            if (sessao == null)
                return jsonErro("Este video nao esta sendo codificado "
                        + "(talvez ja tenha sido salvo ou cancelado).");
            if (sessao.quadros >= 1800)
                return jsonErro("Este video ja tem 1800 quadros, o maximo.");
            try {
                byte[] rgba = Base64.decode(rgbaBase64, Base64.DEFAULT);
                int esperado = sessao.largura * sessao.altura * 4;
                if (rgba.length != esperado)
                    return jsonErro("Quadro com tamanho errado: esperava "
                            + esperado + " bytes RGBA e recebi " + rgba.length + ".");
                int indice = sessao.codec.dequeueInputBuffer(10_000_000);
                if (indice < 0)
                    return jsonErro("O codificador de video nao aceitou o quadro "
                            + (sessao.quadros + 1) + " a tempo.");
                int tamanho;
                Image imagem = null;
                try { imagem = sessao.codec.getInputImage(indice); }
                catch (Exception e) { /* usa o buffer cru */ }
                if (imagem != null) {
                    preencherImagem(sessao, imagem, rgba);
                    tamanho = sessao.largura * sessao.altura * 3 / 2;
                } else {
                    ByteBuffer entrada = sessao.codec.getInputBuffer(indice);
                    if (entrada == null)
                        return jsonErro("O codificador nao deu buffer de entrada.");
                    tamanho = preencherBuffer(sessao, entrada, rgba);
                }
                long ptsUs = sessao.quadros * 1_000_000L / sessao.fps;
                sessao.codec.queueInputBuffer(indice, 0, tamanho, ptsUs, 0);
                sessao.quadros++;
                drenarVideo(sessao, false);
                return jsonOk();
            } catch (Exception e) {
                limparSessaoVideo(videoSessoes.remove(id), true);
                return jsonErro("Erro ao codificar o quadro do video: "
                        + e.getMessage());
            }
        }
    }

    private String videoSalvarInterno(String id, String nome) {
        synchronized (videoLock) {
            SessaoVideo sessao = videoSessoes.remove(id);
            if (sessao == null)
                return jsonErro("Este video nao esta sendo codificado "
                        + "(talvez ja tenha sido salvo ou cancelado).");
            String nomeSeguro = nome == null ? "" : new File(nome).getName();
            if (!nomeSeguro.toLowerCase().endsWith(".mp4")
                    || nomeSeguro.length() <= 4) {
                limparSessaoVideo(sessao, true);
                return jsonErro("O nome do video precisa terminar em .mp4.");
            }
            if (sessao.quadros == 0) {
                limparSessaoVideo(sessao, true);
                return jsonErro("Este video ainda nao tem nenhum quadro.");
            }
            try {
                int indice = sessao.codec.dequeueInputBuffer(10_000_000);
                if (indice < 0) throw new IllegalStateException(
                        "o codificador nao aceitou o fim do video");
                long ptsUs = sessao.quadros * 1_000_000L / sessao.fps;
                sessao.codec.queueInputBuffer(indice, 0, 0, ptsUs,
                        MediaCodec.BUFFER_FLAG_END_OF_STREAM);
                long limite = System.currentTimeMillis() + 20_000;
                boolean fim = false;
                while (!fim && System.currentTimeMillis() < limite)
                    fim = drenarVideo(sessao, true);
                if (!fim) throw new IllegalStateException(
                        "o codificador nao terminou o video a tempo");
                if (!sessao.muxerIniciado) throw new IllegalStateException(
                        "o codificador nao produziu nenhum quadro");
                // para codec e muxer antes de mover o arquivo
                try { sessao.codec.stop(); } catch (Exception e) { /* idem */ }
                try { sessao.codec.release(); } catch (Exception e) { /* idem */ }
                sessao.codec = null;
                sessao.muxer.stop();
                sessao.muxer.release();
                sessao.muxer = null;
                sessao.encerrada = true;
                File pasta = new File(raiz, "programas");
                pasta.mkdirs();
                File destino = new File(pasta, nomeSeguro);
                if (!sessao.temporario.renameTo(destino)) {
                    try (InputStream in = new FileInputStream(sessao.temporario);
                         OutputStream out = new FileOutputStream(destino)) {
                        byte[] buf = new byte[65536]; int n;
                        while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
                    }
                    sessao.temporario.delete();
                }
                JSONObject o = new JSONObject();
                o.put("ok", true);
                o.put("caminho", destino.getAbsolutePath());
                o.put("nome", nomeSeguro);
                o.put("tamanho", destino.length());
                o.put("quadros", sessao.quadros);
                return o.toString();
            } catch (Exception e) {
                limparSessaoVideo(sessao, true);
                return jsonErro("Nao consegui terminar o MP4: " + e.getMessage());
            }
        }
    }

    private String videoCancelarInterno(String id) {
        synchronized (videoLock) {
            limparSessaoVideo(videoSessoes.remove(id), true);
            return jsonOk();
        }
    }

    // abrir/compartilhar: copia para o cache e serve pelo ApkProvider
    // existente (ele serve arquivo do cache pelo nome); o tipo video/mp4
    // vai explicito no Intent, com permissao de leitura temporaria.
    private String videoAbrirCompartilhar(String caminhoRelativo,
                                          boolean compartilhar) {
        try {
            File origem = arquivoSeguro(caminhoRelativo == null ? "" : caminhoRelativo);
            String canonRaiz = raiz.getCanonicalPath();
            if (!origem.getCanonicalPath().startsWith(canonRaiz + File.separator)
                    || !origem.isFile()
                    || !origem.getName().toLowerCase().endsWith(".mp4"))
                return jsonErro("Video nao encontrado na pasta do Univerdroid: "
                        + caminhoRelativo);
            File copia = new File(getCacheDir(), origem.getName());
            try (InputStream in = new FileInputStream(origem);
                 OutputStream out = new FileOutputStream(copia)) {
                byte[] buf = new byte[65536]; int n;
                while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            }
            Uri uri = Uri.parse("content://com.chaeeeeeeerim.univerdroid.apk/"
                    + Uri.encode(copia.getName()));
            runOnUiThread(() -> {
                try {
                    Intent intent;
                    if (compartilhar) {
                        intent = new Intent(Intent.ACTION_SEND);
                        intent.setType("video/mp4");
                        intent.putExtra(Intent.EXTRA_STREAM, uri);
                        intent.setClipData(ClipData.newUri(
                                getContentResolver(), copia.getName(), uri));
                        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                        startActivity(Intent.createChooser(intent,
                                "Compartilhar video"));
                    } else {
                        intent = new Intent(Intent.ACTION_VIEW);
                        intent.setDataAndType(uri, "video/mp4");
                        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                        startActivity(intent);
                    }
                } catch (Exception e) {
                    Toast.makeText(MainActivity.this,
                            "Nao consegui abrir o video: " + e.getMessage(),
                            Toast.LENGTH_LONG).show();
                }
            });
            return jsonOk();
        } catch (Exception e) {
            return jsonErro("Nao consegui preparar o video: " + e.getMessage());
        }
    }

    // ---------- ponte JS ----------
    public class Ponte {
        @JavascriptInterface
        public String info() {
            JSONObject o = new JSONObject();
            try {
                o.put("pasta", raiz.getAbsolutePath());
                o.put("versaoApp", "1.2.0");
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
                conn.setRequestProperty("User-Agent", "Univerdroid/1.2.0 (UM)");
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
                conn.setRequestProperty("User-Agent", "Univerdroid/1.2.0 (UM)");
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
        public String videoIniciar(String id, int largura, int altura, int fps) {
            return videoIniciarInterno(id, largura, altura, fps);
        }

        @JavascriptInterface
        public String videoQuadro(String id, String rgbaBase64) {
            return videoQuadroInterno(id, rgbaBase64);
        }

        @JavascriptInterface
        public String videoSalvar(String id, String nome) {
            return videoSalvarInterno(id, nome);
        }

        @JavascriptInterface
        public String videoCancelar(String id) {
            return videoCancelarInterno(id);
        }

        @JavascriptInterface
        public String videoAbrir(String caminhoRelativo) {
            return videoAbrirCompartilhar(caminhoRelativo, false);
        }

        @JavascriptInterface
        public String videoCompartilhar(String caminhoRelativo) {
            return videoAbrirCompartilhar(caminhoRelativo, true);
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
