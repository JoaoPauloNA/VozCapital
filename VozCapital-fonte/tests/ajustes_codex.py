"""QA estritamente estático. Não abre a interface ou chama TCC."""
from pathlib import Path
src=Path("src/main.rs").read_text()
panel=src.split("fn codex_panel",1)[1].split("matches!(state, Ok(true))\n}",1)[0]
for label in ["Ignorar Proteção do Sistema e dos Apps","Adicionar (+)","Solicitações recentes","VozCapital","Escolher apps","Apenas a prévia","Privacidade e Segurança"]:
    assert label in panel,label
assert 'Privacy_Accessibility' not in src
assert 'x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension' in src
assert 'permission::request(ID)' in panel
assert 'ui.button("Autorizar ChatGPT / Codex").clicked()' in panel
src += Path("src/mac.rs").read_text()
assert 'Prévia confirmada no campo' in src
assert 'aguardando prévia' in src
assert 'self.d.modified()' in Path("src/mac.rs").read_text()
print("Painel, caminho restrito e estados de prévia OK")
