pub const CODES:[&str;9]=["en","zh-Hans","zh-Hant","ja","ko","de","fr","it","es"];
pub const LANGUAGES:[&str;9]=["English","简体中文","繁體中文","日本語","한국어","Deutsch","Français","Italiano","Español"];
// Every UI string has exactly nine entries in the requested stable language order.
pub type Label=[&'static str;9];
pub const TITLE:Label=["Wishlist","愿望清单","願望清單","ウィッシュリスト","찜 목록","Wunschliste","Liste de souhaits","Lista desideri","Lista de deseos"];
pub const REGISTER:Label=["Add to Wishlist","加入愿望清单","加入願望清單","ウィッシュリストに登録","찜 등록","Zur Wunschliste","Ajouter à la liste de souhaits","Aggiungi alla lista desideri","Añadir a la lista de deseos"];
pub const REGISTER_ACTION:Label=["Add to wishlist","加入愿望清单","加入願望清單","ウィッシュリストに登録","찜 목록에 등록","Zur Wunschliste hinzufügen","Ajouter à la liste de souhaits","Aggiungi alla lista desideri","Añadir a la lista de deseos"];
pub const REGISTERED_SLOT:Label=["(Already registered)","（已登记）","（已登錄）","（登録済みです）","(이미 등록되어 있습니다)","(Bereits eingetragen)","(Déjà enregistré)","(Già registrato)","(Ya registrado)"];
pub const NOTICE_TEST:Label=["Notification test","通知测试","通知測試","通知テスト","소재 충족 알림 테스트","Benachrichtigungstest","Test des notifications","Test notifiche","Prueba de notificaciones"];
#[cfg_attr(not(feature="debug-ui"),allow(dead_code))] // debug-ui builds
pub const TEST_CASE:Label=["Test case","测试场景","測試情境","テスト項目","테스트 종류","Testfall","Scénario de test","Tipo di test","Caso de prueba"];
pub const NOTICE_SCENARIOS:[Label;3]=[
 ["2 at once","同时2个","同時2個","2件同時","2개 동시 표시","2 gleichzeitig","2 simultanées","2 simultanee","2 simultáneas"],
 ["2 with a 2-second interval","2个，间隔2秒","2個，間隔2秒","2秒間隔で2件","2초 간격으로 2개","2 im Abstand von 2 Sekunden","2 espacées de 2 secondes","2 a distanza di 2 secondi","2 con intervalo de 2 segundos"],
 ["4 at once (2 visible + 2 queued)","同时4个（显示2个、等待2个）","同時4個（顯示2個、等待2個）","4件同時（表示2件・待機2件）","4개 동시 (표시 2개 + 대기 2개)","4 gleichzeitig (2 sichtbar + 2 wartend)","4 simultanées (2 visibles + 2 en attente)","4 simultanee (2 visibili + 2 in coda)","4 simultáneas (2 visibles + 2 en cola)"]
];
pub const NOTICE_TEST_HELP:Label=["Sample notifications only. Inventory and wishlist stay unchanged.\nA: replay. D-pad left/right: change test. B: close.","仅显示示例通知，不改变素材或清单。\nA重播，十字键左右切换，B关闭。","僅顯示範例通知，不變更素材或清單。\nA重播，方向鍵左右切換，B關閉。","サンプル通知のみ。所持品・登録内容は変更しません。\nAで再生、十字キー左右で切替、Bで閉じます。","예제 알림만 표시하며 소재와 찜 목록은 변경하지 않습니다.\nA 다시 재생 / 십자키 좌우 테스트 변경 / B 닫기","Nur Beispielmeldungen. Inventar und Liste bleiben erhalten.\nA: erneut. Steuerkreuz links/rechts: Test ändern. B: schließen.","Exemples uniquement. Inventaire et liste inchangés.\nA : rejouer. Gauche/droite : autre test. B : fermer.","Solo notifiche di esempio. Inventario e lista invariati.\nA: ripeti. Sinistra/destra: cambia test. B: chiudi.","Solo avisos de ejemplo. Inventario y lista sin cambios.\nA: repetir. Izquierda/derecha: cambiar prueba. B: cerrar."];
pub const VISIBLE:Label=["Visible","显示","顯示","表示","표시 중","Sichtbar","Visibles","Visibili","Visibles"];
pub const QUEUED:Label=["Queued","等待","等待","待機","대기","Wartend","En attente","In coda","En cola"];
pub const TEST_FINISHED:Label=["Complete — press A to replay.","已完成，按A重播。","已完成，按A重播。","完了。Aで再生します。","테스트 완료 — A로 다시 재생합니다.","Fertig — A zum Wiederholen.","Terminé — A pour rejouer.","Completato — A per ripetere.","Completado — A para repetir."];
pub const REPLAY:Label=["Replay","重播","重播","再生","다시 재생","Wiederholen","Rejouer","Ripeti","Repetir"];
pub const REGISTER_TITLE:Label=["Register equipment","登记装备","登錄裝備","装備の登録","찜 목록 등록 화면","Ausrüstung eintragen","Enregistrer un équipement","Registra equipaggiamento","Registrar equipo"];
pub const TARGET:Label=["Equipment to register","要登记的装备","要登錄的裝備","登録する装備","등록할 장비","Einzutragende Ausrüstung","Équipement à enregistrer","Equipaggiamento da registrare","Equipo que registrar"];
pub const LIST:Label=["Registered equipment","已登记装备","已登錄裝備","登録リスト","등록 목록","Eingetragene Ausrüstung","Équipements enregistrés","Equipaggiamento registrato","Equipo registrado"];
pub const TOTAL:Label=["Total materials","所需素材合计","所需素材合計","合計必要素材","합계 필요 소재","Materialbedarf gesamt","Total des matériaux","Materiali totali","Materiales totales"];
pub const MATERIALS:Label=["Required materials","所需素材","所需素材","必要素材","필요 소재","Benötigte Materialien","Matériaux requis","Materiali necessari","Materiales necesarios"];
pub const EMPTY:Label=["Empty","未登记","未登錄","未登録","미등록","Leer","Vide","Vuoto","Vacío"];
pub const NOTICE:Label=["All required materials have been gathered.","所需素材已齐备。","所需素材已齊備。","必要素材が揃いました。","필요 소재가 갖추어졌습니다.","Alle benötigten Materialien sind vorhanden.","Tous les matériaux nécessaires sont réunis.","Tutti i materiali necessari sono disponibili.","Has reunido todos los materiales necesarios."];
pub const CONFIRM:Label=["Confirm","确定","確定","決定","결정","Bestätigen","Confirmer","Conferma","Confirmar"];
pub const BACK:Label=["Back","返回","返回","戻る","돌아가기","Zurück","Retour","Indietro","Volver"];
pub const DELETE:Label=["Remove","删除","刪除","削除","삭제","Entfernen","Supprimer","Rimuovi","Eliminar"];
pub const CLEAR_ALL:Label=["Delete all","全部删除","全部刪除","すべて削除","전부 삭제","Alle löschen","Tout supprimer","Elimina tutto","Borrar todo"];
pub const CLEAR_QUESTION:Label=["Delete every entry in the wishlist.\nContinue?","将删除愿望清单的全部内容。\n是否继续？","將刪除願望清單的全部內容。\n是否繼續？","ウィッシュリストをすべて削除します。\nよろしいですか？","찜 목록을 전부 삭제합니다.\n그렇게 하시겠습니까?","Alle Einträge der Wunschliste löschen.\nFortfahren?","Supprimer toute la liste de souhaits.\nContinuer ?","Eliminare tutta la lista desideri.\nContinuare?","Se borrará toda la lista de deseos.\n¿Continuar?"];
pub const DELETE_QUESTION:Label=["Delete the registered contents.\nContinue?","删除登记内容。\n是否继续？","刪除登錄內容。\n是否繼續？","登録内容を削除します。\nよろしいですか？","등록 내용을 삭제합니다.\n그렇게 하시겠습니까?","Registrierten Eintrag löschen.\nFortfahren?","Supprimer le contenu enregistré.\nContinuer ?","Eliminare il contenuto registrato.\nContinuare?","Se eliminará el registro.\n¿Continuar?"];
pub const REPLACE_QUESTION:Label=["Overwrite registered contents.\nContinue?","将覆盖登记内容。\n是否继续？","將覆蓋登錄內容。\n是否繼續？","登録内容を上書きします。\nよろしいですか？","등록 내용을 덮어씁니다.\n그렇게 하시겠습니까?","Eintrag wird überschrieben.\nFortfahren?","Écraser le contenu enregistré.\nContinuer ?","Sovrascrivere il contenuto.\nContinuare?","Se sobrescribirá el registro.\n¿Continuar?"];
pub const YES:Label=["Yes","是","是","はい","예","Ja","Oui","Sì","Sí"];
pub const NO:Label=["No","否","否","いいえ","아니요","Nein","Non","No","No"];
pub const NO_EQUIPMENT:Label=["No equipment","无装备","無裝備","装備なし","장비 없음","Keine Ausrüstung","Aucun équipement","Nessun equipaggiamento","Sin equipo"];
#[cfg_attr(not(feature="debug-ui"),allow(dead_code))] // debug-ui builds
pub const CAPTURE_SOUND:Label=["Start sound capture","开始捕获声音","開始擷取音效","効果音の記録開始","소리 캡처 시작","Tonaufnahme starten","Capturer les sons","Cattura suoni","Capturar sonidos"];
#[cfg_attr(not(feature="debug-ui"),allow(dead_code))] // debug-ui builds
pub const STOP_SOUND:Label=["Stop sound capture","停止捕获","停止擷取","記録停止","소리 캡처 중지","Aufnahme stoppen","Arrêter la capture","Ferma cattura","Detener captura"];
pub const DUPLICATE:Label=["This recipe is already registered.","此配方已登记。","此配方已登錄。","このレシピは登録済みです。","이미 등록한 장비·레시피입니다.","Dieses Rezept ist bereits eingetragen.","Cette recette est déjà enregistrée.","Questa ricetta è già registrata.","Esta receta ya está registrada."];
pub const SAVE_FAILED:Label=["Save failed. Your change was not applied. Try again.","保存失败，未应用更改。请重试。","儲存失敗，未套用變更。請重試。","保存に失敗しました。変更は適用されません。","저장하지 못해 변경을 적용하지 않았습니다. 다시 시도하세요.","Speichern fehlgeschlagen. Änderung nicht übernommen.","Échec de sauvegarde. Modification non appliquée.","Salvataggio fallito. Modifica non applicata.","Error al guardar. No se aplicó el cambio."];
pub const PICK:Label=["Select a registration slot.","请选择登记目标。","請選擇登錄目標。","登録先を選択してください。","등록 대상을 선택하십시오.","Wähle einen Eintragsplatz.","Sélectionnez un emplacement d’inscription.","Seleziona lo spazio di registrazione.","Selecciona el espacio de registro."];
pub const GROUP:Label=["Category upgrade materials","类别强化素材","類別強化素材","カテゴリ強化素材","카테고리 강화 소재","Kategorie-Aufwertungsmaterial","Matériaux de catégorie","Materiali potenziamento categoria","Materiales de mejora de categoría"];
pub const SHARED:Label=["Check the registered materials.","查看已登记的素材。","查看已登錄的素材。","登録されている素材を確認します。","등록되어 있는 소재를 확인합니다.","Registrierte Materialien prüfen.","Consultez les matériaux enregistrés.","Controlla i materiali registrati.","Consulta los materiales registrados."];
pub const PREVIEW:Label=["Inspect UI panels","检查界面面板","檢查介面面板","UIパネル確認","UI 패널 검수","UI-Panels prüfen","Inspecter les panneaux","Controlla pannelli UI","Revisar paneles UI"];
pub const DETAILS:Label=["Equipment details","装备详情","裝備詳情","装備詳細","장비 세부 정보","Ausrüstungsdetails","Détails équipement","Dettagli equipaggiamento","Detalles del equipo"];
pub const SKILLS:Label=["Equipment skills","装备技能","裝備技能","装備スキル","장비 스킬","Ausrüstungsfähigkeiten","Talents équipement","Abilità equipaggiamento","Habilidades del equipo"];
pub const COST:Label=["Required zenny","所需金钱","所需金錢","必要金額","필요 금액","Benötigte Zenny","Zenny requis","Zenny necessari","Zenny necesarios"];
pub const CLOSE:Label=["Close","关闭","關閉","閉じる","닫기","Schließen","Fermer","Chiudi","Cerrar"];
pub const DONE:Label=["Registered.","已登记。","已登錄。","登録しました。","등록했습니다.","Eingetragen.","Enregistré.","Registrato.","Registrado."];
pub const RARITY:Label=["Rarity","稀有度","稀有度","レア度","희귀도","Seltenheit","Rareté","Rarità","Rareza"];
pub const ATTACK:Label=["Attack","攻击力","攻擊力","攻撃力","공격력","Angriff","Attaque","Attacco","Ataque"];
pub const DEFENSE:Label=["Base defense","基础防御力","基礎防禦力","基本防御力","기본 방어력","Basis-Verteidigung","Défense de base","Difesa base","Defensa base"];
pub const SLOTS:Label=["Slots","孔位","孔位","スロット","슬롯","Slots","Fentes","Slot","Ranuras"];

pub const SHARPNESS:Label=["Sharpness","斩味","斬味","斬れ味","예리도","Schärfe","Tranchant","Affilatura","Afilado"];
pub const AFFINITY:Label=["Affinity","会心率","會心率","会心率","회심률","Affinität","Affinité","Affinità","Afinidad"];

#[cfg_attr(not(feature="debug-ui"),allow(dead_code))] // debug-ui builds
pub const SOUND_IDS:Label=["Open: 1 | Close: 2 | Cursor: 4 | Inspect: 6\nPage: 7 | Tabs: 27 | Registered: 31","打开: 1 | 关闭: 2 | 光标: 4 | 查看: 6\n翻页: 7 | 标签页: 27 | 登记完成: 31","開啟: 1 | 關閉: 2 | 游標: 4 | 查看: 6\n翻頁: 7 | 分頁: 27 | 登錄完成: 31","開く: 1 | 戻る: 2 | カーソル: 4 | 確認: 6\nページ: 7 | タブ: 27 | 登録完了: 31","열기: 1 | 닫기: 2 | 커서: 4 | 상세: 6\n페이지: 7 | 탭: 27 | 등록 완료: 31","Öffnen: 1 | Zurück: 2 | Cursor: 4 | Details: 6\nSeite: 7 | Tabs: 27 | Eingetragen: 31","Ouvrir : 1 | Retour : 2 | Curseur : 4 | Détails : 6\nPage : 7 | Onglets : 27 | Inscription : 31","Apri: 1 | Indietro: 2 | Cursore: 4 | Dettagli: 6\nPagina: 7 | Schede: 27 | Registrato: 31","Abrir: 1 | Volver: 2 | Cursor: 4 | Detalles: 6\nPágina: 7 | Pestañas: 27 | Registro: 31"];
#[cfg_attr(not(feature="debug-ui"),allow(dead_code))] // debug-ui builds
pub const ENTER_GAME:Label=["Load a character to open Wishlist.","载入角色后可打开愿望清单。","載入角色後可開啟願望清單。","キャラクターを読み込んでから開いてください。","캐릭터로 게임을 시작한 뒤 열 수 있습니다.","Zum Öffnen einen Charakter laden.","Chargez un personnage pour ouvrir la liste.","Carica un personaggio per aprire la lista.","Carga un personaje para abrir la lista."];

pub const PICK_ENTRY:Label=["Select the registered entry to view.","请选择要查看的登记内容。","請選擇要查看的登錄內容。","確認したい登録内容を選択してください。","확인하고 싶은 등록 내용을 선택하십시오.","Wähle den Eintrag, den du ansehen möchtest.","Sélectionnez le contenu enregistré à consulter.","Seleziona la voce registrata da visualizzare.","Selecciona el registro que quieras consultar."];

pub const INSPECT_ENTRY:Label=["View the registered contents.","查看登记内容。","查看登錄內容。","登録内容を確認します。","등록 내용을 확인합니다.","Registrierten Eintrag ansehen.","Consultez le contenu enregistré.","Visualizza il contenuto registrato.","Consulta el contenido registrado."];


pub const QUICK_REMOVE:Label=["Remove from Wishlist","移出愿望清单","移出願望清單","ウィッシュリストから外す","찜 삭제","Von der Wunschliste","Retirer de la liste de souhaits","Togli dalla lista desideri","Quitar de la lista de deseos"];

// Preference controls are distinct from automatic wishlist-entry persistence.
pub const SETTINGS_DEFAULTS:Label=["Defaults","默认值","預設值","初期設定","기본값","Standardwerte","Valeurs par défaut","Predefiniti","Predeterminados"];
pub const SETTINGS_SAVE:Label=["Save settings","保存设置","儲存設定","設定を保存","설정 저장","Einstellungen speichern","Enregistrer les réglages","Salva impostazioni","Guardar ajustes"];
pub const SETTINGS_PENDING:Label=["Unsaved changes.","有未保存的更改。","有未儲存的變更。","未保存の変更があります。","저장하지 않은 변경 사항이 있습니다.","Ungespeicherte Änderungen.","Modifications non enregistrées.","Modifiche non salvate.","Cambios sin guardar."];
pub const SETTINGS_SAVED:Label=["Settings saved.","设置已保存。","設定已儲存。","設定を保存しました。","설정을 저장했습니다.","Einstellungen gespeichert.","Réglages enregistrés.","Impostazioni salvate.","Ajustes guardados."];
pub const SETTINGS_FAILED:Label=["Could not save settings. Changes are active for this session only. Try again.","无法保存设置。更改仅在本次运行中生效，请重试。","無法儲存設定。變更僅於本次執行生效，請重試。","設定を保存できませんでした。変更は今回の起動中のみ有効です。再試行してください。","설정을 저장하지 못했습니다. 변경 사항은 이번 실행 중에만 적용됩니다. 다시 시도하세요.","Speichern fehlgeschlagen. Änderungen gelten nur für diese Sitzung. Erneut versuchen.","Échec de sauvegarde. Modifications actives pour cette session uniquement. Réessayez.","Salvataggio fallito. Modifiche attive solo per questa sessione. Riprova.","No se guardaron los ajustes. Los cambios solo se aplican a esta sesión. Reinténtalo."];

pub const BINDINGS_TITLE:Label=["Button / key bindings","按钮 / 按键绑定","按鈕 / 按鍵綁定","ボタン / キー割り当て","버튼 / 키 바인딩","Tastenbelegung","Affectation boutons / touches","Assegnazione pulsanti / tasti","Asignación de botones / teclas"];
pub const BINDINGS_CONTROLLER:Label=["Controller","手柄","控制器","ゲームパッド","패드","Controller","Manette","Controller","Mando"];
pub const BINDINGS_KEYBOARD:Label=["Keyboard","键盘","鍵盤","キーボード","키보드","Tastatur","Clavier","Tastiera","Teclado"];

pub const PAD_BINDINGS_TITLE:Label=["Button bindings","按钮绑定","按鈕綁定","ボタン割り当て","버튼 바인딩","Controller-Belegung","Affectation des boutons","Assegnazione pulsanti","Asignación de botones"];

pub const SORT:Label=["Sort","排序","排序","並べ替え","정렬","Sortieren","Trier","Ordina","Ordenar"];
pub const SORT_PRIMARY:Label=["Sort order","排序依据","排序依據","並び順","정렬 기준","Sortierkriterium","Critère de tri","Criterio principale","Criterio principal"];
pub const SORT_SECONDARY:Label=["Secondary order","次级排序","次要排序","追加の並び順","추가 정렬","Zusatzkriterium","Critère secondaire","Criterio secondario","Criterio secundario"];
pub const SORT_CRITERIA:[Label;3]=[
 ["Registration order","登记顺序","登錄順序","登録順","등록순","Registrierungsreihenfolge","Ordre d’inscription","Ordine di registrazione","Orden de registro"],
 ["Materials ready first","素材齐备优先","素材齊備優先","素材充足を優先","소재 충족 우선","Materialien vorhanden zuerst","Matériaux réunis en premier","Prima materiali disponibili","Materiales reunidos primero"],
 ["Missing materials first","素材不足优先","素材不足優先","素材不足を優先","소재 부족 우선","Fehlende Materialien zuerst","Matériaux manquants en premier","Prima materiali mancanti","Materiales faltantes primero"]];
pub const SORT_CATEGORIES:[Label;6]=[
 ["None","无","無","なし","없음","Keine","Aucun","Nessuno","Ninguno"],
 ["Weapons","武器","武器","武器","무기","Waffen","Armes","Armi","Armas"],
 ["Armor","防具","防具","防具","방어구","Rüstung","Armures","Armature","Armaduras"],
 ["Decorations","装饰品","裝飾品","装飾品","장식품","Dekorationen","Joyaux","Decorazioni","Adornos"],
 ["Palico weapons","随从武器","隨從武器","オトモ武器","동반자 무기","Palico-Waffen","Armes de Palico","Armi compagno","Armas de camarada"],
 ["Palico armor","随从防具","隨從防具","オトモ防具","동반자 방어구","Palico-Rüstung","Armures de Palico","Armature compagno","Armaduras de camarada"]];
pub const SORT_WAIT:Label=["Checking material counts. Please try again shortly.","正在确认素材数量，请稍后重试。","正在確認素材數量，請稍後重試。","素材数を確認中です。しばらくしてから再試行してください。","소재 정보를 확인하고 있습니다. 잠시 후 다시 시도하십시오.","Materialbestand wird geprüft. Bitte gleich erneut versuchen.","Vérification des matériaux. Réessayez dans un instant.","Verifica dei materiali in corso. Riprova tra poco.","Comprobando materiales. Inténtalo de nuevo en un momento."];

pub const LANGUAGE_FAILED:Label=["Language resources could not be loaded. The previous language is retained.","无法加载语言资源，已保留原语言。","無法載入語言資源，已保留原語言。","言語データを読み込めませんでした。以前の言語を維持します。","언어 리소스를 불러오지 못했습니다. 기존 언어를 유지합니다.","Sprachdateien konnten nicht geladen werden. Die bisherige Sprache bleibt aktiv.","Impossible de charger les ressources. La langue précédente est conservée.","Impossibile caricare la lingua. Rimane attiva quella precedente.","No se pudo cargar el idioma. Se mantiene el anterior."];

pub const ENABLE_LOGGING:Label=["Enable logging","启用日志记录","啟用日誌記錄","ログ記録を有効にする","로그 기록 활성화","Protokollierung aktivieren","Activer la journalisation","Abilita registrazione log","Activar registro de diagnóstico"];
// Skill-Simulator guest link: hint labels and dialog text ("{}" is a count).
pub const SET_REGISTER:Label=["Add Set to Wishlist","整套加入愿望清单","整套加入願望清單","セットをウィッシュリストに登録","찜 세트 등록","Set zur Wunschliste","Ensemble à la liste de souhaits","Set alla lista desideri","Conjunto a la lista de deseos"];
pub const SET_QUESTION:Label=["Add {} armor pieces to the wishlist.\nContinue?","将{}件防具加入愿望清单。\n是否继续？","將{}件防具加入願望清單。\n是否繼續？","防具{}部位をウィッシュリストに登録します。\nよろしいですか？","방어구 {}부위를 찜 목록에 등록합니다.\n그렇게 하시겠습니까?","{} Rüstungsteile zur Wunschliste hinzufügen.\nFortfahren?","Ajouter {} pièces d'armure à la liste.\nContinuer ?","Aggiungere {} pezzi d'armatura alla lista.\nContinuare?","Se añadirán {} piezas de armadura.\n¿Continuar?"];
pub const PART_QUESTION:Label=["Add this armor piece to the wishlist.\nContinue?","将此防具加入愿望清单。\n是否继续？","將此防具加入願望清單。\n是否繼續？","この防具をウィッシュリストに登録します。\nよろしいですか？","이 방어구를 찜 목록에 등록합니다.\n그렇게 하시겠습니까?","Dieses Rüstungsteil zur Wunschliste hinzufügen.\nFortfahren?","Ajouter cette pièce d'armure à la liste.\nContinuer ?","Aggiungere questo pezzo d'armatura alla lista.\nContinuare?","Se añadirá esta pieza de armadura.\n¿Continuar?"];
pub const SHORT:Label=["The wishlist needs {} more free slots.\nNothing was added.","愿望清单还缺{}个空位。\n未加入任何防具。","願望清單還缺{}個空位。\n未加入任何防具。","ウィッシュリストの空きが{}つ足りません。\n何も登録していません。","찜 목록 자리가 {}칸 부족합니다.\n아무것도 등록하지 않았습니다.","Es fehlen {} freie Plätze.\nNichts wurde eingetragen.","Il manque {} emplacements libres.\nRien n'a été ajouté.","Mancano {} posti liberi.\nNon è stato aggiunto nulla.","Faltan {} espacios libres.\nNo se añadió nada."];
pub const REMOVED:Label=["Removed.","已删除。","已刪除。","削除しました。","삭제했습니다.","Entfernt.","Retiré.","Rimosso.","Quitado."];
// Why a set piece is not added from Skill-Simulator, and the overflow count.
pub const REASON_OWNED:Label=["Owned","已拥有","已擁有","所持済み","보유 중","Im Besitz","Possédé","Posseduto","En posesión"];
pub const REASON_REWARD:Label=["Quest reward","任务奖励","任務獎勵","クエスト報酬","퀘스트 보상","Questbelohnung","Récompense","Ricompensa","Recompensa"];
pub const REASON_REGISTERED:Label=["Already added","已加入","已加入","登録済み","이미 찜함","Schon eingetragen","Déjà ajouté","Già aggiunto","Ya añadido"];
pub const REASON_NO_RECIPE:Label=["Not craftable","无法生产","無法生產","生産不可","제작 불가","Nicht herstellbar","Non fabricable","Non forgiabile","No fabricable"];
pub const QUEST_SHORT:Label=["{} short","缺{}个","缺{}個","{}個不足","{}개 부족","{} fehlen","{} manquants","mancano {}","faltan {}"];
pub const QUEST_OTHERS:Label=["+{} more elsewhere","另有{}种（其他途径）","另有{}種（其他途徑）","ほか{}種（他で入手）","그 외 {}종 (다른 곳에서)","+{} weitere anderswo","+{} autres ailleurs","+{} altri altrove","+{} más en otro lugar"];
pub const QUEST_COMBINED:Label=["With other wishes: {item} {n} short","加上其他愿望：{item}缺{n}个","加上其他願望：{item}缺{n}個","他の登録と合わせると{item}が{n}個不足","다른 찜과 합치면 {item} {n}개 부족","Mit anderen Wünschen: {item} fehlt {n}×","Avec les autres souhaits : {item} −{n}","Con gli altri desideri: {item} −{n}","Con otros deseos: {item} −{n}"];
pub const QUEST_GEAR:Label=["Wishlist gear","愿望装备","願望裝備","登録装備","찜 장비","Wunschausrüstung","Équipement souhaité","Equip. desiderato","Equipo deseado"];
pub const QUEST_ICONS:Label=["Show wishlist info at the quest counter","在任务柜台显示愿望清单信息","在任務櫃台顯示願望清單資訊","クエストカウンターにウィッシュリスト情報を表示","퀘스트 카운터에 찜 정보 표시","Wunschlisten-Infos am Questschalter zeigen","Infos de la liste au comptoir des quêtes","Info lista desideri al banco missioni","Info de deseos en el mostrador de misiones"];
pub const QUEST_FIELD:Label=["Include gathering materials","包括采集素材","包括採集素材","採取素材も含める","필드(채집) 소재도 포함","Sammelmaterial einbeziehen","Inclure les matériaux de récolte","Includi materiali da raccolta","Incluir materiales de recolección"];
pub const SMITHY_BUTTON:Label=["Show the Wishlist button at the smithy","在加工屋显示愿望清单按钮","在加工屋顯示願望清單按鈕","加工屋にウィッシュリストボタンを表示","가공점에 찜 목록 버튼 표시","Wunschliste-Schaltfläche in der Schmiede zeigen","Afficher le bouton Liste de souhaits à la forge","Mostra il pulsante Lista desideri alla fucina","Mostrar el botón Lista de deseos en la herrería"];
pub const MORE:Label=["+{} more","另有{}件","另有{}件","ほか{}件","외 {}개","+{} weitere","+{} autres","+{} altri","+{} más"];
