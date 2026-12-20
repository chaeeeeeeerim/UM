#!/usr/bin/env python3
"""Gera assets/www/bundled.js a partir de assets-src/ (manual, exemplos e
bibliotecas oficiais copiados do repo UM). Rode apos atualizar assets-src."""
import json, os
base = os.path.join(os.path.dirname(__file__), '..')
src = os.path.join(base, 'assets-src')
def ler(p):
    with open(p, encoding='utf-8') as f: return f.read()
dados = {
    'manual': ler(os.path.join(src, 'manual.md')),
    'exemplos': {f[:-3]: ler(os.path.join(src, 'exemplos', f))
                 for f in sorted(os.listdir(os.path.join(src, 'exemplos'))) if f.endswith('.um')},
    'bibliotecas': {f[:-3]: ler(os.path.join(src, 'bibliotecas', f))
                    for f in sorted(os.listdir(os.path.join(src, 'bibliotecas'))) if f.endswith('.um')},
}
saida = os.path.join(base, 'assets', 'www', 'bundled.js')
with open(saida, 'w', encoding='utf-8') as f:
    f.write('/* Gerado por tools/gerar-bundled.py a partir de assets-src/. Nao editar a mao. */\n')
    f.write('window.BUNDLED = ' + json.dumps(dados, ensure_ascii=False) + ';\n')
print('bundled.js:', os.path.getsize(saida), 'bytes;',
      len(dados['exemplos']), 'exemplos,', len(dados['bibliotecas']), 'bibliotecas')
