// UI strings in English, Czech, German, Polish and Ukrainian. Badge text itself is never translated.
// Names go after a colon or a fixed phrase, so they stay in the form people typed them
// (no vocative, no gendered past tense).

export const LANGS = { en: 'English', cs: 'Čeština', de: 'Deutsch', pl: 'Polski', uk: 'Українська' };
const LOCALES = { en: 'en-GB', cs: 'cs-CZ', de: 'de-DE', pl: 'pl-PL', uk: 'uk-UA' };
const STORE = 'kudos-lang';

const STRINGS = {
  en: {
    whyLink: 'Why?', whyTitle: 'Why', close: 'Close',
    kicker: 'Kudos unlocked!',
    'label.common': 'Common kudos', 'label.uncommon': 'Uncommon kudos', 'label.rare': 'Rare kudos', 'label.epic': 'Epic kudos', 'label.legendary': 'Legendary kudos', 'label.unique': 'Unique kudos',
    unlockedBy: 'Unlocked by {name}', from: 'from {name}', fromStart: 'From {name}', signedBy: 'Signed by {name}',
    builderTitle: 'Kudos · Make kudos',
    defaultTitle: 'First kudos', defaultDesc: 'Open the site and make your first kudos.',
    'field.t': 'Title', 'field.d': 'Description', 'field.i': 'Icon', 'field.r': 'Rarity', 'field.to': 'For whom', 'field.by': 'From whom', 'field.on': 'When', 'field.k': 'Key',
    descHint: 'What they did, in a line or two.', pickIcon: 'Pick an icon', iconHint: 'One emoji, or up to two letters.',
    moreEmoji: 'More emoji', searchEmoji: 'Search emoji', noEmoji: 'Nothing found',
    emojiTitle: 'Kudos · Emoji', emojiHeading: 'Emoji', emojiIntro: 'Click an emoji to copy it, then paste it where you need it.', emojiCopied: '{emoji} copied',
    'emoji.g0': 'Smileys & emotion', 'emoji.g1': 'People & body', 'emoji.g3': 'Animals & nature', 'emoji.g4': 'Food & drink', 'emoji.g5': 'Travel & places', 'emoji.g6': 'Activities', 'emoji.g7': 'Objects', 'emoji.g8': 'Symbols', 'emoji.g9': 'Flags',
    editHint: 'Tap any part of the card to change it.',
    copyLink: 'Copy link', copyEmbed: 'Copy embed code', download: 'Download image', makeOne: 'Make one',
    linkCopied: 'Link copied', embedCopied: 'Embed code copied', copyFailed: 'Couldn’t copy, so copy it from here',
    myKudos: 'My kudos', newKudos: 'New kudos', more: 'More', names: 'Your names', namesHint: 'The names you go by, separated by commas. The first one signs your new kudos. Together they sort all your kudos into mine, sent and received, except the ones you sorted yourself.', namesExample: 'Robin, Rob', 'section.hall': 'Hall', hallTitle: 'Hall of Fame', hallMore: 'Show me others', showMore: 'Show more', showLess: 'Show less', 'section.kudos': 'Kudos', 'section.profile': 'Profile', addToMine: 'Add to my collection', added: 'Added to your collection', edit: 'Edit', save: 'Save', saved: 'Saved', cancel: 'Cancel', haveIt: 'You already have these kudos',
    makeCopy: 'Make a copy', remove: 'Remove from collection', removed: 'Removed', undo: 'Undo',
    signedLocked: 'Editing signed kudos needs the signing key.', 'signer.import': 'Use my key', 'signer.imported': 'Your key is in this browser now', 'signer.wrong': 'This isn’t the key of anyone who signs kudos here', signer: 'Signing key', 'signer.none': 'For those who sign kudos on this site: with your key in this browser, you can edit the ones you signed.', 'signer.hint': 'The key of {owner} is in this browser, so kudos they signed can be edited here. It isn’t synced and isn’t in backups.', 'signer.forget': 'Remove the key', editedSince: 'You have edited these since this link was made.', showAsSent: 'Show the link as it came', asSent: 'This is the link as it came, without your edits.', showMine: 'Show my version',
    tags: 'Tags', tagsHint: 'Only you see these labels.', newTag: 'tag', tagName: 'Tag name', add: 'Add', noTags: 'No tags yet. Add one with “+ tag” under a card.', takeOff: 'Remove: {tag}', tagUsed: 'Kudos with this tag: {count}', editTagsHint: 'Rename a tag, or delete it from all your kudos.', rename: 'Rename', delete: 'Delete', tagDeleted: 'Tag deleted: {tag}',
    kind: 'Mine, sent or received', all: 'All', 'tag.mine': 'mine', 'tag.sent': 'sent', 'tag.received': 'received', 'kind.mine': 'mine', 'kind.sent': 'sent', 'kind.received': 'received',
    filters: 'Filters', year: 'Year', shown: 'Showing {shown} of {total}', clearFilters: 'Clear filters', noMatch: 'Nothing matches these filters.', pages: 'Pages', previous: 'Previous', next: 'Next',
    backup: 'Backup', backupHint: 'Without sync, your collection lives only in this browser. Clearing the browser’s data deletes it, and some browsers do that by themselves when you haven’t visited for a while. Save a copy now and then. Restoring adds the kudos from a backup to the ones you have.',
    backupSave: 'Save a backup', backupCopy: 'Copy as text', backupCopied: 'Backup copied', backupRestore: 'Restore a backup', restored: 'Added: {added}. Already here or unreadable: {skipped}.', badBackup: 'Couldn’t restore this file.', saveFailed: 'This browser didn’t save the change. Its storage may be full or blocked.',
    'sync.off': 'Sync off', 'sync.unpaired': 'Unpaired', 'sync.waiting': 'Saving…', 'sync.syncing': 'Syncing…', 'sync.offline': 'Offline', 'sync.error': 'Sync problem', 'sync.full': 'Too big to sync', 'sync.day': 'Sync paused', 'sync.busy': 'Saving…', 'sync.pending': 'Not synced yet', 'sync.ok': 'Synced',
    'sync.line.ok': 'Up to date. Last synced at {time}.', 'sync.line.pending': 'Not synced yet.', 'sync.line.offline': 'Offline. Your changes are safe here and will sync when you’re back online.',
    'sync.line.error': 'The last sync failed. It will try again.', 'sync.line.busy': 'Too many saves in a short time. The rest will sync by itself in a while.',
    'sync.line.full': 'Your collection is too big to sync, so new changes stay on this device. Remove some kudos to continue.', 'sync.line.day': 'Sync has reached its limit for today. Your changes are safe here and will sync later.',
    'sync.line.new': 'Too many collections were started from your network today. Try again tomorrow.', 'sync.title': 'Sync your devices',
    'sync.intro': 'Keep the same collection on your phone and computer. No account: your devices share a secret code, and your collection is encrypted before it leaves them.', 'sync.turnOn': 'Turn on sync',
    'sync.haveCode': 'I have a code',
    'sync.wasUnpaired': 'Another device unpaired all the others. Your kudos are still here, but no longer sync. To continue, pair again with the new code.', 'sync.isOn': 'Sync is on',
    'sync.space': 'Sync space is {percent}% full. At 100%, new changes stay on this device.', 'sync.saveCode': 'Save your code somewhere safe.',
    'sync.saveCodeWhy': 'If you lose every device and the code, nobody can open the synced copy, not even us.', 'sync.codeSaved': 'I’ve saved it', 'sync.pairOther': 'Pair another device',
    'sync.pairOtherHint': 'Scan this with its camera, or open the link there. Anyone with this code can see and change your collection.', 'sync.qr': 'QR code for pairing', 'sync.copyPair': 'Copy pairing link',
    'sync.pairCopied': 'Pairing link copied', 'sync.words': 'Show as words', 'sync.wordsHint': 'Type these 24 words on the other device, in this order.', 'sync.thisDevice': 'This device', 'sync.now': 'Sync now',
    'sync.turnOff': 'Turn off here', 'sync.turnedOff': 'Sync is off here. Your kudos stay.', 'sync.lost': 'Lost a device?',
    'sync.lostHint': 'Unpairing makes a new code. Other devices keep the kudos they have, but stop syncing until you pair them again. The synced copy is deleted if no device opens it for two years.',
    'sync.unpair': 'Unpair all devices', 'sync.unpairAsk': 'Unpair all devices?', 'sync.unpairHint': 'This device keeps syncing under a new code. The old code stops working, so save the new one.',
    'sync.othersOff': 'Other devices are unpaired', 'sync.notUnpaired': 'Nothing was unpaired.', 'sync.pair': 'Pair', 'sync.pairTitle': 'Pair this device',
    'sync.pairHint': 'Paste the pairing link from your other device, or type its 24 words. Use only a code of your own: whoever has it sees this collection too.', 'sync.pairField': 'Pairing link or 24 words',
    'sync.pairMerge': 'The kudos already here will be combined with the synced ones. Nothing is deleted.', 'sync.pairLeaves': 'This device already syncs with a code. If you pair it with another one, it leaves the devices it syncs with now.', 'sync.badCode': 'That doesn’t look right. Check the link, or the spelling and order of the words.',
    'sync.noSuchCode': 'Nothing is synced under this code. Check it on the other device.', 'sync.paired': 'Paired. Kudos here now: {count}.', 'sync.cutOff': 'This device was unpaired', 'sync.details': 'Details',
    footer: 'Your collection stays in this browser unless you turn on sync, which encrypts it first. A link holds its own kudos. Nothing is tracked.', donate: '💙💛 Donate to Come Back Alive', whyThanks: "Kudos is free and its source is open. If it made your day, donate to Come Back Alive (Повернись живим), a Ukrainian foundation that helps Ukraine's defenders.", source: 'Source', language: 'Language',
    cantOpen: 'These kudos won’t open', readFailed: 'Something went wrong reading this link.', failed: 'Something went wrong.',
    'err.broken_link': 'Broken link.', 'err.too_big': 'These kudos are too big.', 'err.broken_badge': 'Broken kudos.',
    'err.not_text': 'Field "{field}" must be text.', 'err.no_title': 'The kudos need a title.', 'err.too_long': 'Field "{field}" is longer than {max} characters.',
    'err.bad_icon': 'The icon is one emoji or up to two letters.', 'err.bad_tier': 'Unknown rarity "{tier}".', 'err.bad_date': 'The date must look like 2026, 2026-12 or 2026-12-13.',
    'err.bad_key_id': 'Broken key id.', 'err.link_too_long': 'This link is too long.', 'err.newer_version': 'These kudos were made by a newer version of the site.',
    'err.unsigned': "These kudos aren't signed, so they aren't real.", 'err.unknown_key': "These kudos are signed with a key the site doesn't know.",
    'err.no_crypto': "This browser can't check signatures yet. Try an up-to-date Chrome, Firefox or Safari.", 'err.bad_signature': 'The signature on these kudos is not verified.',
  },
  cs: {
    whyLink: 'Proč?', whyTitle: 'Proč', close: 'Zavřít',
    kicker: 'Kudos odemčeno!',
    'label.common': 'Běžné kudos', 'label.uncommon': 'Neobvyklé kudos', 'label.rare': 'Vzácné kudos', 'label.epic': 'Epické kudos', 'label.legendary': 'Legendární kudos', 'label.unique': 'Unikátní kudos',
    unlockedBy: 'Odemčeno: {name}', from: 'uděluje: {name}', fromStart: 'Uděluje: {name}', signedBy: 'Podepsáno: {name}',
    builderTitle: 'Kudos · Vytvoř kudos',
    defaultTitle: 'První kudos', defaultDesc: 'Otevři stránku a vytvoř svoje první kudos.',
    'field.t': 'Název', 'field.d': 'Popis', 'field.i': 'Ikona', 'field.r': 'Vzácnost', 'field.to': 'Komu', 'field.by': 'Od koho', 'field.on': 'Kdy', 'field.k': 'Klíč',
    descHint: 'Co se povedlo, v jedné dvou větách.', pickIcon: 'Vyber ikonu', iconHint: 'Jeden emoji, nebo až dvě písmena.',
    moreEmoji: 'Další emoji', searchEmoji: 'Hledat emoji', noEmoji: 'Nic nenalezeno',
    emojiTitle: 'Kudos · Emoji', emojiHeading: 'Emoji', emojiIntro: 'Klikni na emoji, zkopíruje se, a vlož ho, kam potřebuješ.', emojiCopied: '{emoji} zkopírováno',
    'emoji.g0': 'Smajlíci a emoce', 'emoji.g1': 'Lidé a tělo', 'emoji.g3': 'Zvířata a příroda', 'emoji.g4': 'Jídlo a pití', 'emoji.g5': 'Cestování a místa', 'emoji.g6': 'Aktivity', 'emoji.g7': 'Předměty', 'emoji.g8': 'Symboly', 'emoji.g9': 'Vlajky',
    editHint: 'Klepni na kteroukoli část karty a změň ji.',
    copyLink: 'Kopírovat odkaz', copyEmbed: 'Kopírovat kód pro vložení', download: 'Stáhnout obrázek', makeOne: 'Vytvořit vlastní',
    linkCopied: 'Odkaz zkopírován', embedCopied: 'Kód zkopírován', copyFailed: 'Nepodařilo se zkopírovat, zkopíruj to odsud',
    myKudos: 'Moje kudos', newKudos: 'Nové kudos', more: 'Další', names: 'Tvoje jména', namesHint: 'Jména, pod kterými vystupuješ, oddělená čárkami. Prvním se podepíšou tvoje nová kudos. Podle všech se tvoje kudos roztřídí na moje, poslané a dostané, kromě těch, které roztřídíš ručně.', namesExample: 'Robin, Rob', 'section.hall': 'Síň', hallTitle: 'Síň slávy', hallMore: 'Ukázat jiné', showMore: 'Zobrazit víc', showLess: 'Zobrazit míň', 'section.kudos': 'Kudos', 'section.profile': 'Profil', addToMine: 'Přidat do mé sbírky', added: 'Přidáno do sbírky', edit: 'Upravit', save: 'Uložit', saved: 'Uloženo', cancel: 'Zrušit', haveIt: 'Tohle kudos už máš',
    makeCopy: 'Vytvořit kopii', remove: 'Odebrat ze sbírky', removed: 'Odebráno', undo: 'Vrátit zpět',
    signedLocked: 'K úpravě podepsaného kudos je potřeba podpisový klíč.', 'signer.import': 'Použít můj klíč', 'signer.imported': 'Tvůj klíč je teď v tomto prohlížeči', 'signer.wrong': 'Tohle není klíč nikoho, kdo tu kudos podepisuje', signer: 'Podpisový klíč', 'signer.none': 'Pro ty, kdo na téhle stránce kudos podepisují: s klíčem v tomhle prohlížeči můžeš upravovat ta, která jsou jím podepsaná.', 'signer.hint': 'V tomto prohlížeči je klíč, kterým podepisuje {owner}, takže se tu podepsaná kudos dají upravit. Nesynchronizuje se a není v zálohách.', 'signer.forget': 'Odebrat klíč', editedSince: 'Od vytvoření tohoto odkazu proběhly úpravy.', showAsSent: 'Ukázat odkaz, jak přišel', asSent: 'Takhle odkaz přišel, bez tvých úprav.', showMine: 'Ukázat moji verzi',
    tags: 'Štítky', tagsHint: 'Tyhle štítky vidíš jen ty.', newTag: 'štítek', tagName: 'Název štítku', add: 'Přidat', noTags: 'Zatím žádné štítky. Přidej je pomocí „+ štítek“ pod kartou.', takeOff: 'Odebrat: {tag}', tagUsed: 'Kudos s tímto štítkem: {count}', editTagsHint: 'Přejmenuj štítek, nebo ho smaž ze všech svých kudos.', rename: 'Přejmenovat', delete: 'Smazat', tagDeleted: 'Štítek smazán: {tag}',
    kind: 'Moje, poslané nebo dostané', all: 'Vše', 'tag.mine': 'moje', 'tag.sent': 'poslané', 'tag.received': 'dostané', 'kind.mine': 'moje', 'kind.sent': 'poslané', 'kind.received': 'dostané',
    filters: 'Filtry', year: 'Rok', shown: 'Zobrazeno {shown} z {total}', clearFilters: 'Zrušit filtry', noMatch: 'Těmto filtrům nic neodpovídá.', pages: 'Stránky', previous: 'Předchozí', next: 'Další',
    backup: 'Záloha', backupHint: 'Bez synchronizace je tvoje sbírka jen v tomhle prohlížeči. Vymazání dat prohlížeče ji smaže a některé prohlížeče to po delší době bez návštěvy udělají samy. Čas od času si ulož kopii. Obnovení přidá kudos ze zálohy k těm, která máš.',
    backupSave: 'Uložit zálohu', backupCopy: 'Kopírovat jako text', backupCopied: 'Záloha zkopírována', backupRestore: 'Obnovit zálohu', restored: 'Přidáno: {added}. Už tu jsou nebo nejdou přečíst: {skipped}.', badBackup: 'Tenhle soubor se nepodařilo obnovit.', saveFailed: 'Prohlížeč změnu neuložil. Jeho úložiště je možná plné nebo blokované.',
    'sync.off': 'Bez synchronizace', 'sync.unpaired': 'Odpojeno', 'sync.waiting': 'Ukládám…', 'sync.syncing': 'Synchronizuji…', 'sync.offline': 'Offline', 'sync.error': 'Chyba synchronizace', 'sync.full': 'Moc velké', 'sync.day': 'Pozastaveno', 'sync.busy': 'Ukládám…', 'sync.pending': 'Zatím nesynchronizováno', 'sync.ok': 'Synchronizováno',
    'sync.line.ok': 'Vše aktuální. Poslední synchronizace v {time}.', 'sync.line.pending': 'Zatím nesynchronizováno.',
    'sync.line.offline': 'Jsi offline. Změny jsou tu v bezpečí a synchronizují se, až budeš zase online.', 'sync.line.error': 'Poslední synchronizace se nepovedla. Zkusí se znovu.',
    'sync.line.busy': 'Moc uložení za krátkou dobu. Zbytek se za chvíli synchronizuje sám.',
    'sync.line.full': 'Tvoje sbírka je na synchronizaci moc velká, takže nové změny zůstávají v tomhle zařízení. Odeber pár kudos a půjde to dál.',
    'sync.line.day': 'Synchronizace pro dnešek vyčerpala svůj limit. Změny jsou tu v bezpečí a synchronizují se později.', 'sync.line.new': 'Z tvojí sítě dnes vzniklo moc sbírek. Zkus to zítra.',
    'sync.title': 'Synchronizuj svá zařízení', 'sync.intro': 'Měj stejnou sbírku v telefonu i v počítači. Bez účtu: zařízení sdílejí tajný kód a sbírka se zašifruje, než je opustí.', 'sync.turnOn': 'Zapnout synchronizaci',
    'sync.haveCode': 'Mám kód',
    'sync.wasUnpaired': 'Jiné zařízení odpojilo všechna ostatní. Tvoje kudos tu zůstávají, ale už se nesynchronizují. Pokud chceš pokračovat, spáruj zařízení znovu novým kódem.', 'sync.isOn': 'Synchronizace je zapnutá',
    'sync.space': 'Místo pro synchronizaci je plné z {percent} %. Při 100 % zůstanou nové změny jen v tomhle zařízení.', 'sync.saveCode': 'Ulož si kód na bezpečné místo.',
    'sync.saveCodeWhy': 'Když přijdeš o všechna zařízení i o kód, synchronizovanou kopii už nikdo neotevře, ani my.', 'sync.codeSaved': 'Mám ho uložený', 'sync.pairOther': 'Spárovat další zařízení',
    'sync.pairOtherHint': 'Naskenuj kód jeho fotoaparátem, nebo na něm otevři odkaz. Kdo má tenhle kód, může tvoji sbírku vidět i měnit.', 'sync.qr': 'QR kód pro spárování', 'sync.copyPair': 'Kopírovat párovací odkaz',
    'sync.pairCopied': 'Párovací odkaz zkopírován', 'sync.words': 'Ukázat jako slova', 'sync.wordsHint': 'Napiš těchto 24 slov na druhém zařízení, v tomhle pořadí.', 'sync.thisDevice': 'Tohle zařízení',
    'sync.now': 'Synchronizovat teď', 'sync.turnOff': 'Vypnout tady', 'sync.turnedOff': 'Synchronizace je tu vypnutá. Tvoje kudos zůstávají.', 'sync.lost': 'Ztracené zařízení?',
    'sync.lostHint': 'Odpojení vytvoří nový kód. Ostatním zařízením kudos zůstanou, ale přestanou se synchronizovat, dokud je znovu nespáruješ. Když synchronizovanou kopii dva roky žádné zařízení neotevře, smaže se.',
    'sync.unpair': 'Odpojit všechna zařízení', 'sync.unpairAsk': 'Odpojit všechna zařízení?', 'sync.unpairHint': 'Tohle zařízení se bude dál synchronizovat pod novým kódem. Starý kód přestane platit, tak si ulož ten nový.',
    'sync.othersOff': 'Ostatní zařízení jsou odpojená', 'sync.notUnpaired': 'Nic se neodpojilo.', 'sync.pair': 'Spárovat', 'sync.pairTitle': 'Spárovat tohle zařízení',
    'sync.pairHint': 'Vlož párovací odkaz z druhého zařízení, nebo napiš jeho 24 slov. Použij jen vlastní kód: kdo ho má, uvidí i tuhle sbírku.', 'sync.pairField': 'Párovací odkaz nebo 24 slov',
    'sync.pairMerge': 'Kudos, která tu už jsou, se spojí se synchronizovanými. Nic se nesmaže.', 'sync.pairLeaves': 'Tohle zařízení už se synchronizuje pod jiným kódem. Když ho spáruješ s novým, opustí zařízení, se kterými se synchronizuje teď.', 'sync.badCode': 'Tohle nevypadá správně. Zkontroluj odkaz, nebo pravopis a pořadí slov.',
    'sync.noSuchCode': 'Pod tímhle kódem nic synchronizovaného není. Zkontroluj ho na druhém zařízení.', 'sync.paired': 'Spárováno. Počet kudos tady: {count}.', 'sync.cutOff': 'Tohle zařízení bylo odpojeno',
    'sync.details': 'Podrobnosti',
    footer: 'Tvoje sbírka zůstává v tomhle prohlížeči, dokud nezapneš synchronizaci, a ta ji nejdřív zašifruje. Odkaz si své kudos nese v sobě. Nic se nesleduje.', donate: '💙💛 Přispěj na Vrať se živý', whyThanks: 'Kudos je zdarma a jeho zdrojový kód je otevřený. Jestli ti udělal radost, přispěj ukrajinské nadaci Vrať se živý (Повернись живим), která pomáhá obráncům Ukrajiny.', source: 'Zdrojový kód', language: 'Jazyk',
    cantOpen: 'Tohle kudos nejde otevřít', readFailed: 'Při čtení odkazu se něco pokazilo.', failed: 'Něco se pokazilo.',
    'err.broken_link': 'Poškozený odkaz.', 'err.too_big': 'Tohle kudos je moc velké.', 'err.broken_badge': 'Poškozené kudos.',
    'err.not_text': 'Pole „{field}“ musí být text.', 'err.no_title': 'Kudos potřebuje název.', 'err.too_long': 'Pole „{field}“ je delší než {max} znaků.',
    'err.bad_icon': 'Ikona je jeden emoji, nebo až dvě písmena.', 'err.bad_tier': 'Neznámá vzácnost „{tier}“.', 'err.bad_date': 'Datum musí vypadat jako 2026, 2026-12 nebo 2026-12-13.',
    'err.bad_key_id': 'Poškozené ID klíče.', 'err.link_too_long': 'Tenhle odkaz je moc dlouhý.', 'err.newer_version': 'Tohle kudos vzniklo v novější verzi stránky.',
    'err.unsigned': 'Tohle kudos není podepsané, takže není pravé.', 'err.unknown_key': 'Kudos je podepsané klíčem, který stránka nezná.',
    'err.no_crypto': 'Tenhle prohlížeč zatím neumí ověřit podpisy. Zkus aktuální Chrome, Firefox nebo Safari.', 'err.bad_signature': 'Podpis tohoto kudos není ověřený.',
  },
  de: {
    whyLink: 'Warum?', whyTitle: 'Warum', close: 'Schließen',
    kicker: 'Kudos freigeschaltet!',
    'label.common': 'Gewöhnliches Kudos', 'label.uncommon': 'Ungewöhnliches Kudos', 'label.rare': 'Seltenes Kudos', 'label.epic': 'Episches Kudos', 'label.legendary': 'Legendäres Kudos', 'label.unique': 'Einzigartiges Kudos',
    unlockedBy: 'Freigeschaltet von {name}', from: 'von {name}', fromStart: 'Von {name}', signedBy: 'Signiert von {name}',
    builderTitle: 'Kudos · Kudos erstellen',
    defaultTitle: 'Erste Kudos', defaultDesc: 'Öffne die Seite und erstelle deine ersten Kudos.',
    'field.t': 'Titel', 'field.d': 'Beschreibung', 'field.i': 'Symbol', 'field.r': 'Seltenheit', 'field.to': 'Für wen', 'field.by': 'Von wem', 'field.on': 'Wann', 'field.k': 'Schlüssel',
    descHint: 'Was geschafft wurde, in ein, zwei Sätzen.', pickIcon: 'Symbol wählen', iconHint: 'Ein Emoji oder bis zu zwei Buchstaben.',
    moreEmoji: 'Mehr Emojis', searchEmoji: 'Emoji suchen', noEmoji: 'Nichts gefunden',
    emojiTitle: 'Kudos · Emojis', emojiHeading: 'Emojis', emojiIntro: 'Klick auf ein Emoji, um es zu kopieren, und füg es ein, wo du es brauchst.', emojiCopied: '{emoji} kopiert',
    'emoji.g0': 'Smileys & Emotionen', 'emoji.g1': 'Menschen & Körper', 'emoji.g3': 'Tiere & Natur', 'emoji.g4': 'Essen & Trinken', 'emoji.g5': 'Reisen & Orte', 'emoji.g6': 'Aktivitäten', 'emoji.g7': 'Objekte', 'emoji.g8': 'Symbole', 'emoji.g9': 'Flaggen',
    editHint: 'Tippe auf einen Teil der Karte, um ihn zu ändern.',
    copyLink: 'Link kopieren', copyEmbed: 'Einbettungscode kopieren', download: 'Bild herunterladen', makeOne: 'Eigenen erstellen',
    linkCopied: 'Link kopiert', embedCopied: 'Einbettungscode kopiert', copyFailed: 'Kopieren hat nicht geklappt, kopiere es von hier',
    myKudos: 'Meine Kudos', newKudos: 'Neues Kudos', more: 'Mehr', names: 'Deine Namen', namesHint: 'Deine Namen und Spitznamen, durch Kommas getrennt. Der erste unterschreibt deine neuen Kudos. Zusammen sortieren sie alle deine Kudos in meine, gesendete und erhaltene, außer denen, die du selbst sortiert hast.', namesExample: 'Robin, Rob', 'section.hall': 'Halle', hallTitle: 'Ruhmeshalle', hallMore: 'Andere zeigen', showMore: 'Mehr anzeigen', showLess: 'Weniger anzeigen', 'section.kudos': 'Kudos', 'section.profile': 'Profil', addToMine: 'Zu meiner Sammlung hinzufügen', added: 'Zur Sammlung hinzugefügt', edit: 'Bearbeiten', save: 'Speichern', saved: 'Gespeichert', cancel: 'Abbrechen', haveIt: 'Dieses Kudos hast du schon',
    makeCopy: 'Kopie erstellen', remove: 'Aus der Sammlung entfernen', removed: 'Entfernt', undo: 'Rückgängig',
    signedLocked: 'Um signierte Kudos zu bearbeiten, brauchst du den Signaturschlüssel.', 'signer.import': 'Meinen Schlüssel verwenden', 'signer.imported': 'Dein Schlüssel ist jetzt in diesem Browser', 'signer.wrong': 'Das ist kein Schlüssel von jemandem, der hier Kudos signiert', signer: 'Signaturschlüssel', 'signer.none': 'Für alle, die auf dieser Seite Kudos signieren: Mit deinem Schlüssel in diesem Browser kannst du die damit signierten bearbeiten.', 'signer.hint': 'Der Schlüssel von {owner} ist in diesem Browser, daher lassen sich damit signierte Kudos hier bearbeiten. Er wird nicht synchronisiert und ist in keiner Sicherung.', 'signer.forget': 'Schlüssel entfernen', editedSince: 'Du hast dieses Kudos bearbeitet, seit dieser Link entstand.', showAsSent: 'Link zeigen, wie er ankam', asSent: 'So kam der Link an, ohne deine Änderungen.', showMine: 'Meine Version zeigen',
    tags: 'Tags', tagsHint: 'Nur du siehst diese Schildchen.', newTag: 'Tag', tagName: 'Name des Tags', add: 'Hinzufügen', noTags: 'Noch keine Tags. Füge einen mit „+ Tag“ unter einer Karte hinzu.', takeOff: 'Entfernen: {tag}', tagUsed: 'Kudos mit diesem Tag: {count}', editTagsHint: 'Benenne einen Tag um oder lösche ihn von allen deinen Kudos.', rename: 'Umbenennen', delete: 'Löschen', tagDeleted: 'Tag gelöscht: {tag}',
    kind: 'Meine, gesendet oder erhalten', all: 'Alle', 'tag.mine': 'meine', 'tag.sent': 'gesendet', 'tag.received': 'erhalten', 'kind.mine': 'meins', 'kind.sent': 'gesendet', 'kind.received': 'erhalten',
    filters: 'Filter', year: 'Jahr', shown: '{shown} von {total}', clearFilters: 'Filter zurücksetzen', noMatch: 'Nichts passt zu diesen Filtern.', pages: 'Seiten', previous: 'Zurück', next: 'Weiter',
    backup: 'Sicherung', backupHint: 'Ohne Synchronisierung liegt deine Sammlung nur in diesem Browser. Wenn du die Browserdaten löschst, ist sie weg, und manche Browser löschen sie nach längerer Zeit ohne Besuch von selbst. Speichere ab und zu eine Kopie. Beim Wiederherstellen kommen die Kudos aus der Sicherung zu deinen dazu.',
    backupSave: 'Sicherung speichern', backupCopy: 'Als Text kopieren', backupCopied: 'Sicherung kopiert', backupRestore: 'Sicherung wiederherstellen', restored: 'Hinzugefügt: {added}. Schon da oder nicht lesbar: {skipped}.', badBackup: 'Diese Datei ließ sich nicht wiederherstellen.', saveFailed: 'Der Browser hat die Änderung nicht gespeichert. Vielleicht ist sein Speicher voll oder blockiert.',
    'sync.off': 'Sync aus', 'sync.unpaired': 'Getrennt', 'sync.waiting': 'Speichert…', 'sync.syncing': 'Synchronisiert…', 'sync.offline': 'Offline', 'sync.error': 'Sync-Problem', 'sync.full': 'Zu groß', 'sync.day': 'Sync pausiert', 'sync.busy': 'Speichert…', 'sync.pending': 'Noch nicht synchron', 'sync.ok': 'Synchron',
    'sync.line.ok': 'Alles aktuell. Zuletzt synchronisiert um {time}.', 'sync.line.pending': 'Noch nicht synchronisiert.',
    'sync.line.offline': 'Offline. Deine Änderungen sind hier sicher und werden synchronisiert, sobald du wieder online bist.', 'sync.line.error': 'Die letzte Synchronisierung ist fehlgeschlagen. Es wird erneut versucht.',
    'sync.line.busy': 'Zu viele Speichervorgänge in kurzer Zeit. Der Rest wird bald von selbst synchronisiert.',
    'sync.line.full': 'Deine Sammlung ist zu groß für die Synchronisierung, neue Änderungen bleiben auf diesem Gerät. Entferne ein paar Kudos, damit es weitergeht.',
    'sync.line.day': 'Die Synchronisierung hat ihr Tageslimit erreicht. Deine Änderungen sind hier sicher und werden später synchronisiert.',
    'sync.line.new': 'Aus deinem Netzwerk wurden heute zu viele Sammlungen angelegt. Versuch es morgen wieder.', 'sync.title': 'Geräte synchronisieren',
    'sync.intro': 'Dieselbe Sammlung auf Handy und Computer. Ohne Konto: Deine Geräte teilen einen geheimen Code, und die Sammlung wird verschlüsselt, bevor sie sie verlässt.', 'sync.turnOn': 'Synchronisierung einschalten',
    'sync.haveCode': 'Ich habe einen Code',
    'sync.wasUnpaired': 'Ein anderes Gerät hat alle übrigen getrennt. Deine Kudos sind noch hier, werden aber nicht mehr synchronisiert. Kopple das Gerät mit dem neuen Code, um weiterzumachen.', 'sync.isOn': 'Synchronisierung ist an',
    'sync.space': 'Der Sync-Speicher ist zu {percent} % voll. Bei 100 % bleiben neue Änderungen auf diesem Gerät.', 'sync.saveCode': 'Bewahre deinen Code sicher auf.',
    'sync.saveCodeWhy': 'Wenn du alle Geräte und den Code verlierst, kann niemand die synchronisierte Kopie öffnen, auch wir nicht.', 'sync.codeSaved': 'Ist gespeichert', 'sync.pairOther': 'Weiteres Gerät koppeln',
    'sync.pairOtherHint': 'Scanne den Code mit der Kamera des Geräts oder öffne dort den Link. Wer diesen Code hat, kann deine Sammlung sehen und ändern.', 'sync.qr': 'QR-Code zum Koppeln', 'sync.copyPair': 'Kopplungslink kopieren',
    'sync.pairCopied': 'Kopplungslink kopiert', 'sync.words': 'Als Wörter anzeigen', 'sync.wordsHint': 'Gib diese 24 Wörter auf dem anderen Gerät in dieser Reihenfolge ein.', 'sync.thisDevice': 'Dieses Gerät',
    'sync.now': 'Jetzt synchronisieren', 'sync.turnOff': 'Hier ausschalten', 'sync.turnedOff': 'Synchronisierung ist hier aus. Deine Kudos bleiben.', 'sync.lost': 'Gerät verloren?',
    'sync.lostHint': 'Beim Trennen entsteht ein neuer Code. Andere Geräte behalten ihre Kudos, synchronisieren aber erst wieder, wenn du sie neu koppelst. Öffnet zwei Jahre lang kein Gerät die synchronisierte Kopie, wird sie gelöscht.',
    'sync.unpair': 'Alle Geräte trennen', 'sync.unpairAsk': 'Alle Geräte trennen?', 'sync.unpairHint': 'Dieses Gerät synchronisiert unter einem neuen Code weiter. Der alte Code gilt nicht mehr, speichere also den neuen.',
    'sync.othersOff': 'Andere Geräte sind getrennt', 'sync.notUnpaired': 'Es wurde nichts getrennt.', 'sync.pair': 'Koppeln', 'sync.pairTitle': 'Dieses Gerät koppeln',
    'sync.pairHint': 'Füge den Kopplungslink von deinem anderen Gerät ein oder gib seine 24 Wörter ein. Nimm nur einen eigenen Code: Wer ihn hat, sieht auch diese Sammlung.', 'sync.pairField': 'Kopplungslink oder 24 Wörter',
    'sync.pairMerge': 'Die Kudos auf diesem Gerät werden mit den synchronisierten zusammengeführt. Nichts wird gelöscht.', 'sync.pairLeaves': 'Dieses Gerät synchronisiert schon mit einem Code. Wenn du es mit einem anderen koppelst, verlässt es die Geräte, mit denen es jetzt synchronisiert.', 'sync.badCode': 'Das sieht nicht richtig aus. Prüfe den Link oder Schreibweise und Reihenfolge der Wörter.',
    'sync.noSuchCode': 'Unter diesem Code ist nichts synchronisiert. Prüfe ihn auf dem anderen Gerät.', 'sync.paired': 'Gekoppelt. Kudos hier: {count}.', 'sync.cutOff': 'Dieses Gerät wurde getrennt', 'sync.details': 'Details',
    footer: 'Deine Sammlung bleibt in diesem Browser, außer du schaltest die Synchronisierung ein, die sie vorher verschlüsselt. Ein Link trägt sein Kudos in sich. Nichts wird verfolgt.', donate: '💙💛 Für Come Back Alive spenden', whyThanks: 'Kudos ist kostenlos und der Quellcode offen. Wenn es dir den Tag versüßt hat, spende an Come Back Alive (Повернись живим), eine ukrainische Stiftung, die die Verteidiger der Ukraine unterstützt.', source: 'Quellcode', language: 'Sprache',
    cantOpen: 'Dieses Kudos lässt sich nicht öffnen', readFailed: 'Beim Lesen des Links ist etwas schiefgelaufen.', failed: 'Etwas ist schiefgelaufen.',
    'err.broken_link': 'Kaputter Link.', 'err.too_big': 'Dieses Kudos ist zu groß.', 'err.broken_badge': 'Kaputtes Kudos.',
    'err.not_text': 'Das Feld „{field}“ muss Text sein.', 'err.no_title': 'Das Kudos braucht einen Titel.', 'err.too_long': 'Das Feld „{field}“ ist länger als {max} Zeichen.',
    'err.bad_icon': 'Das Symbol ist ein Emoji oder bis zu zwei Buchstaben.', 'err.bad_tier': 'Unbekannte Seltenheit „{tier}“.', 'err.bad_date': 'Das Datum muss wie 2026, 2026-12 oder 2026-12-13 aussehen.',
    'err.bad_key_id': 'Kaputte Schlüssel-ID.', 'err.link_too_long': 'Dieser Link ist zu lang.', 'err.newer_version': 'Dieses Kudos stammt aus einer neueren Version der Seite.',
    'err.unsigned': 'Dieses Kudos ist nicht signiert, also ist es nicht echt.', 'err.unknown_key': 'Dieses Kudos ist mit einem Schlüssel signiert, den die Seite nicht kennt.',
    'err.no_crypto': 'Dieser Browser kann noch keine Signaturen prüfen. Versuch ein aktuelles Chrome, Firefox oder Safari.', 'err.bad_signature': 'Die Signatur dieses Kudos ist nicht verifiziert.',
  },
  pl: {
    whyLink: 'Dlaczego?', whyTitle: 'Dlaczego', close: 'Zamknij',
    kicker: 'Kudos odblokowany!',
    'label.common': 'Pospolity kudos', 'label.uncommon': 'Niepospolity kudos', 'label.rare': 'Rzadki kudos', 'label.epic': 'Epicki kudos', 'label.legendary': 'Legendarny kudos', 'label.unique': 'Unikatowy kudos',
    unlockedBy: 'Odblokowano: {name}', from: 'przyznaje: {name}', fromStart: 'Przyznaje: {name}', signedBy: 'Podpisano: {name}',
    builderTitle: 'Kudos · Stwórz kudos',
    defaultTitle: 'Pierwszy kudos', defaultDesc: 'Otwórz stronę i stwórz swój pierwszy kudos.',
    'field.t': 'Tytuł', 'field.d': 'Opis', 'field.i': 'Ikona', 'field.r': 'Rzadkość', 'field.to': 'Komu', 'field.by': 'Od kogo', 'field.on': 'Kiedy', 'field.k': 'Klucz',
    descHint: 'Co się udało, w jednym lub dwóch zdaniach.', pickIcon: 'Wybierz ikonę', iconHint: 'Jedno emoji albo maksymalnie dwie litery.',
    moreEmoji: 'Więcej emoji', searchEmoji: 'Szukaj emoji', noEmoji: 'Nic nie znaleziono',
    emojiTitle: 'Kudos · Emoji', emojiHeading: 'Emoji', emojiIntro: 'Kliknij emoji, żeby je skopiować, i wklej tam, gdzie potrzebujesz.', emojiCopied: '{emoji} skopiowano',
    'emoji.g0': 'Buźki i emocje', 'emoji.g1': 'Ludzie i ciało', 'emoji.g3': 'Zwierzęta i natura', 'emoji.g4': 'Jedzenie i picie', 'emoji.g5': 'Podróże i miejsca', 'emoji.g6': 'Aktywności', 'emoji.g7': 'Przedmioty', 'emoji.g8': 'Symbole', 'emoji.g9': 'Flagi',
    editHint: 'Stuknij dowolną część karty, żeby ją zmienić.',
    copyLink: 'Kopiuj link', copyEmbed: 'Kopiuj kod do osadzenia', download: 'Pobierz obrazek', makeOne: 'Stwórz własne',
    linkCopied: 'Link skopiowany', embedCopied: 'Kod skopiowany', copyFailed: 'Nie udało się skopiować, skopiuj stąd',
    myKudos: 'Moje kudosy', newKudos: 'Nowy kudos', more: 'Więcej', names: 'Twoje imiona', namesHint: 'Imiona i pseudonimy, których używasz, oddzielone przecinkami. Pierwszym podpiszesz nowe kudosy. Razem dzielą wszystkie twoje kudosy na moje, wysłane i otrzymane, oprócz tych posortowanych ręcznie.', namesExample: 'Robin, Rob', 'section.hall': 'Sala', hallTitle: 'Sala sławy', hallMore: 'Pokaż inne', showMore: 'Pokaż więcej', showLess: 'Pokaż mniej', 'section.kudos': 'Kudosy', 'section.profile': 'Profil', addToMine: 'Dodaj do mojej kolekcji', added: 'Dodano do kolekcji', edit: 'Edytuj', save: 'Zapisz', saved: 'Zapisano', cancel: 'Anuluj', haveIt: 'Masz już ten kudos',
    makeCopy: 'Zrób kopię', remove: 'Usuń z kolekcji', removed: 'Usunięto', undo: 'Cofnij',
    signedLocked: 'Do edycji podpisanego kudosa potrzebny jest klucz podpisu.', 'signer.import': 'Użyj mojego klucza', 'signer.imported': 'Twój klucz jest teraz w tej przeglądarce', 'signer.wrong': 'To nie jest klucz nikogo, kto podpisuje tu kudosy', signer: 'Klucz podpisu', 'signer.none': 'Dla tych, którzy podpisują kudosy na tej stronie: z kluczem w tej przeglądarce możesz edytować te, które są nim podpisane.', 'signer.hint': 'W tej przeglądarce jest klucz, którym podpisuje {owner}, więc można tu edytować podpisane nim kudosy. Nie jest synchronizowany i nie ma go w kopiach zapasowych.', 'signer.forget': 'Usuń klucz', editedSince: 'Od powstania tego linku wprowadzono zmiany.', showAsSent: 'Pokaż link w oryginale', asSent: 'To oryginalny link, bez twoich zmian.', showMine: 'Pokaż moją wersję',
    tags: 'Tagi', tagsHint: 'Te etykiety widzisz tylko ty.', newTag: 'tag', tagName: 'Nazwa tagu', add: 'Dodaj', noTags: 'Nie ma jeszcze tagów. Dodaj je przez „+ tag” pod kartą.', takeOff: 'Usuń: {tag}', tagUsed: 'Kudosy z tym tagiem: {count}', editTagsHint: 'Zmień nazwę tagu albo usuń go ze wszystkich swoich kudosów.', rename: 'Zmień nazwę', delete: 'Usuń', tagDeleted: 'Usunięto tag: {tag}',
    kind: 'Moje, wysłane lub otrzymane', all: 'Wszystkie', 'tag.mine': 'moje', 'tag.sent': 'wysłane', 'tag.received': 'otrzymane', 'kind.mine': 'mój', 'kind.sent': 'wysłany', 'kind.received': 'otrzymany',
    filters: 'Filtry', year: 'Rok', shown: 'Widoczne: {shown} z {total}', clearFilters: 'Wyczyść filtry', noMatch: 'Nic nie pasuje do tych filtrów.', pages: 'Strony', previous: 'Poprzednia', next: 'Następna',
    backup: 'Kopia zapasowa', backupHint: 'Bez synchronizacji twoja kolekcja jest tylko w tej przeglądarce. Wyczyszczenie danych przeglądarki ją usunie, a niektóre przeglądarki robią to same po dłuższym czasie bez odwiedzin. Co jakiś czas zapisz kopię. Przywrócenie dodaje kudosy z kopii do tych, które masz.',
    backupSave: 'Zapisz kopię', backupCopy: 'Kopiuj jako tekst', backupCopied: 'Kopia skopiowana', backupRestore: 'Przywróć kopię', restored: 'Dodano: {added}. Już tu są lub są nieczytelne: {skipped}.', badBackup: 'Nie udało się przywrócić tego pliku.', saveFailed: 'Przeglądarka nie zapisała zmiany. Jej pamięć może być pełna lub zablokowana.',
    'sync.off': 'Bez synchronizacji', 'sync.unpaired': 'Odłączono', 'sync.waiting': 'Zapisuję…', 'sync.syncing': 'Synchronizuję…', 'sync.offline': 'Offline', 'sync.error': 'Błąd synchronizacji', 'sync.full': 'Za duża kolekcja', 'sync.day': 'Wstrzymano', 'sync.busy': 'Zapisuję…', 'sync.pending': 'Jeszcze nie zsynchronizowano', 'sync.ok': 'Zsynchronizowano',
    'sync.line.ok': 'Wszystko aktualne. Ostatnia synchronizacja o {time}.', 'sync.line.pending': 'Jeszcze nie zsynchronizowano.',
    'sync.line.offline': 'Brak połączenia. Zmiany są tu bezpieczne i zsynchronizują się, gdy wróci internet.', 'sync.line.error': 'Ostatnia synchronizacja się nie udała. Nastąpi kolejna próba.',
    'sync.line.busy': 'Za dużo zapisów w krótkim czasie. Reszta wkrótce zsynchronizuje się sama.',
    'sync.line.full': 'Twoja kolekcja jest za duża do synchronizacji, więc nowe zmiany zostają na tym urządzeniu. Usuń kilka kudosów, żeby działać dalej.',
    'sync.line.day': 'Synchronizacja wyczerpała dzisiejszy limit. Zmiany są tu bezpieczne i zsynchronizują się później.', 'sync.line.new': 'Z twojej sieci utworzono dziś za dużo kolekcji. Spróbuj jutro.',
    'sync.title': 'Synchronizuj urządzenia', 'sync.intro': 'Ta sama kolekcja na telefonie i komputerze. Bez konta: urządzenia mają wspólny tajny kod, a kolekcja jest szyfrowana, zanim je opuści.', 'sync.turnOn': 'Włącz synchronizację',
    'sync.haveCode': 'Mam kod',
    'sync.wasUnpaired': 'Inne urządzenie odłączyło wszystkie pozostałe. Twoje kudosy nadal tu są, ale już się nie synchronizują. Aby kontynuować, sparuj urządzenie ponownie nowym kodem.', 'sync.isOn': 'Synchronizacja jest włączona',
    'sync.space': 'Miejsce na synchronizację jest zajęte w {percent}%. Przy 100% nowe zmiany zostają na tym urządzeniu.', 'sync.saveCode': 'Zapisz kod w bezpiecznym miejscu.',
    'sync.saveCodeWhy': 'Jeśli stracisz wszystkie urządzenia i kod, nikt nie otworzy zsynchronizowanej kopii, nawet my.', 'sync.codeSaved': 'Kod zapisany', 'sync.pairOther': 'Sparuj kolejne urządzenie',
    'sync.pairOtherHint': 'Zeskanuj kod jego aparatem albo otwórz na nim link. Każdy, kto ma ten kod, może oglądać i zmieniać twoją kolekcję.', 'sync.qr': 'Kod QR do parowania', 'sync.copyPair': 'Kopiuj link parowania',
    'sync.pairCopied': 'Link parowania skopiowany', 'sync.words': 'Pokaż jako słowa', 'sync.wordsHint': 'Wpisz te 24 słowa na drugim urządzeniu, w tej kolejności.', 'sync.thisDevice': 'To urządzenie', 'sync.now': 'Synchronizuj teraz',
    'sync.turnOff': 'Wyłącz tutaj', 'sync.turnedOff': 'Synchronizacja jest tu wyłączona. Twoje kudosy zostają.', 'sync.lost': 'Zgubione urządzenie?',
    'sync.lostHint': 'Odłączenie tworzy nowy kod. Inne urządzenia zachowają swoje kudosy, ale przestaną się synchronizować, dopóki ich znów nie sparujesz. Jeśli przez dwa lata żadne urządzenie nie otworzy zsynchronizowanej kopii, zostanie ona usunięta.',
    'sync.unpair': 'Odłącz wszystkie urządzenia', 'sync.unpairAsk': 'Odłączyć wszystkie urządzenia?', 'sync.unpairHint': 'To urządzenie będzie się dalej synchronizować z nowym kodem. Stary kod przestanie działać, więc zapisz nowy.',
    'sync.othersOff': 'Inne urządzenia są odłączone', 'sync.notUnpaired': 'Niczego nie odłączono.', 'sync.pair': 'Sparuj', 'sync.pairTitle': 'Sparuj to urządzenie',
    'sync.pairHint': 'Wklej link parowania z drugiego urządzenia albo wpisz jego 24 słowa. Używaj tylko własnego kodu: kto go ma, widzi też tę kolekcję.', 'sync.pairField': 'Link parowania albo 24 słowa',
    'sync.pairMerge': 'Kudosy, które już tu są, połączą się z synchronizowanymi. Nic nie zostanie usunięte.', 'sync.pairLeaves': 'To urządzenie już się synchronizuje z innym kodem. Jeśli sparujesz je z nowym, przestanie się synchronizować z dotychczasowymi urządzeniami.', 'sync.badCode': 'Coś się nie zgadza. Sprawdź link albo pisownię i kolejność słów.',
    'sync.noSuchCode': 'Pod tym kodem nic nie jest synchronizowane. Sprawdź go na drugim urządzeniu.', 'sync.paired': 'Sparowano. Liczba kudosów tutaj: {count}.', 'sync.cutOff': 'To urządzenie zostało odłączone',
    'sync.details': 'Szczegóły',
    footer: 'Twoja kolekcja zostaje w tej przeglądarce, chyba że włączysz synchronizację, która najpierw ją szyfruje. Link niesie swój kudos w sobie. Nic nie jest śledzone.', donate: '💙💛 Wesprzyj Wróć żywy', whyThanks: 'Kudos jest darmowe, a jego kod jest otwarty. Jeśli poprawiło ci dzień, wesprzyj ukraińską fundację Wróć żywy (Повернись живим), która pomaga obrońcom Ukrainy.', source: 'Kod źródłowy', language: 'Język',
    cantOpen: 'Nie da się otworzyć tego kudosa', readFailed: 'Coś poszło nie tak przy odczycie linku.', failed: 'Coś poszło nie tak.',
    'err.broken_link': 'Uszkodzony link.', 'err.too_big': 'Ten kudos jest za duży.', 'err.broken_badge': 'Uszkodzony kudos.',
    'err.not_text': 'Pole „{field}” musi być tekstem.', 'err.no_title': 'Kudos potrzebuje tytułu.', 'err.too_long': 'Pole „{field}” jest dłuższe niż {max} znaków.',
    'err.bad_icon': 'Ikona to jedno emoji albo maksymalnie dwie litery.', 'err.bad_tier': 'Nieznana rzadkość „{tier}”.', 'err.bad_date': 'Data musi wyglądać jak 2026, 2026-12 lub 2026-12-13.',
    'err.bad_key_id': 'Uszkodzony identyfikator klucza.', 'err.link_too_long': 'Ten link jest za długi.', 'err.newer_version': 'Ten kudos powstał w nowszej wersji strony.',
    'err.unsigned': 'Ten kudos nie jest podpisany, więc nie jest prawdziwy.', 'err.unknown_key': 'Kudos jest podpisany kluczem, którego strona nie zna.',
    'err.no_crypto': 'Ta przeglądarka nie umie jeszcze sprawdzać podpisów. Spróbuj aktualnego Chrome’a, Firefoksa lub Safari.', 'err.bad_signature': 'Podpis tego kudosa nie jest zweryfikowany.',
  },
  uk: {
    whyLink: 'Чому?', whyTitle: 'Чому', close: 'Закрити',
    kicker: 'Кудос відкрито!',
    'label.common': 'Звичайний кудос', 'label.uncommon': 'Незвичайний кудос', 'label.rare': 'Рідкісний кудос', 'label.epic': 'Епічний кудос', 'label.legendary': 'Легендарний кудос', 'label.unique': 'Унікальний кудос',
    unlockedBy: 'Відкрито: {name}', from: 'вручає: {name}', fromStart: 'Вручає: {name}', signedBy: 'Підписано: {name}',
    builderTitle: 'Kudos · Створи кудос',
    defaultTitle: 'Перший кудос', defaultDesc: 'Відкрий сайт і створи свій перший кудос.',
    'field.t': 'Назва', 'field.d': 'Опис', 'field.i': 'Іконка', 'field.r': 'Рідкість', 'field.to': 'Кому', 'field.by': 'Від кого', 'field.on': 'Коли', 'field.k': 'Ключ',
    descHint: 'Що вдалося, одним-двома реченнями.', pickIcon: 'Обери іконку', iconHint: 'Один емодзі або до двох літер.',
    moreEmoji: 'Більше емодзі', searchEmoji: 'Шукати емодзі', noEmoji: 'Нічого не знайдено',
    emojiTitle: 'Kudos · Емодзі', emojiHeading: 'Емодзі', emojiIntro: 'Натисни на емодзі, щоб скопіювати, і встав його, куди треба.', emojiCopied: '{emoji} скопійовано',
    'emoji.g0': 'Смайлики та емоції', 'emoji.g1': 'Люди й тіло', 'emoji.g3': 'Тварини й природа', 'emoji.g4': 'Їжа й напої', 'emoji.g5': 'Подорожі й місця', 'emoji.g6': 'Дозвілля', 'emoji.g7': 'Предмети', 'emoji.g8': 'Символи', 'emoji.g9': 'Прапори',
    editHint: 'Торкнися будь-якої частини картки, щоб її змінити.',
    copyLink: 'Скопіювати посилання', copyEmbed: 'Скопіювати код для вставки', download: 'Завантажити зображення', makeOne: 'Створити своє',
    linkCopied: 'Посилання скопійовано', embedCopied: 'Код скопійовано', copyFailed: 'Не вдалося скопіювати, скопіюй звідси',
    myKudos: 'Мої кудоси', newKudos: 'Новий кудос', more: 'Ще', names: 'Твої імена', namesHint: 'Імена й псевдоніми, якими ти користуєшся, через кому. Першим підписуються нові кудоси. Разом вони ділять усі твої кудоси на мої, надіслані й отримані, крім тих, які ти впорядкуєш вручну.', namesExample: 'Robin, Rob', 'section.hall': 'Зала', hallTitle: 'Зала слави', hallMore: 'Показати інші', showMore: 'Показати більше', showLess: 'Показати менше', 'section.kudos': 'Кудоси', 'section.profile': 'Профіль', addToMine: 'Додати до моєї колекції', added: 'Додано до колекції', edit: 'Редагувати', save: 'Зберегти', saved: 'Збережено', cancel: 'Скасувати', haveIt: 'Цей кудос у тебе вже є',
    makeCopy: 'Зробити копію', remove: 'Прибрати з колекції', removed: 'Прибрано', undo: 'Повернути',
    signedLocked: 'Щоб редагувати підписаний кудос, потрібен ключ підпису.', 'signer.import': 'Використати мій ключ', 'signer.imported': 'Твій ключ тепер у цьому браузері', 'signer.wrong': 'Це не ключ когось, хто підписує тут кудоси', signer: 'Ключ підпису', 'signer.none': 'Для тих, хто підписує кудоси на цьому сайті: з ключем у цьому браузері можна редагувати ті, що ним підписані.', 'signer.hint': 'У цьому браузері є ключ, яким підписує {owner}, тож підписані ним кудоси можна редагувати тут. Він не синхронізується і не потрапляє в резервні копії.', 'signer.forget': 'Прибрати ключ', editedSince: 'Відтоді, як створено це посилання, кудос змінено.', showAsSent: 'Показати, яким воно прийшло', asSent: 'Таким посилання прийшло, без твоїх змін.', showMine: 'Показати мою версію',
    tags: 'Теги', tagsHint: 'Ці ярлики бачиш лише ти.', newTag: 'тег', tagName: 'Назва тегу', add: 'Додати', noTags: 'Тегів ще немає. Додай їх через «+ тег» під карткою.', takeOff: 'Прибрати: {tag}', tagUsed: 'Кудосів із цим тегом: {count}', editTagsHint: 'Перейменуй тег або видали його з усіх своїх кудосів.', rename: 'Перейменувати', delete: 'Видалити', tagDeleted: 'Тег видалено: {tag}',
    kind: 'Мої, надіслані чи отримані', all: 'Усі', 'tag.mine': 'мої', 'tag.sent': 'надіслані', 'tag.received': 'отримані', 'kind.mine': 'мій', 'kind.sent': 'надісланий', 'kind.received': 'отриманий',
    filters: 'Фільтри', year: 'Рік', shown: 'Показано {shown} з {total}', clearFilters: 'Скинути фільтри', noMatch: 'За цими фільтрами нічого немає.', pages: 'Сторінки', previous: 'Назад', next: 'Далі',
    backup: 'Резервна копія', backupHint: 'Без синхронізації твоя колекція є лише в цьому браузері. Якщо очистити його дані, вона зникне, а деякі браузери роблять це самі, коли довго не заходити. Час від часу зберігай копію. Відновлення додає кудоси з копії до тих, що вже є.',
    backupSave: 'Зберегти копію', backupCopy: 'Скопіювати як текст', backupCopied: 'Копію скопійовано', backupRestore: 'Відновити з копії', restored: 'Додано: {added}. Уже є або не читаються: {skipped}.', badBackup: 'Не вдалося відновити цей файл.', saveFailed: 'Браузер не зберіг зміну. Можливо, його сховище заповнене або заблоковане.',
    'sync.off': 'Без синхронізації', 'sync.unpaired': 'Від’єднано', 'sync.waiting': 'Зберігаю…', 'sync.syncing': 'Синхронізую…', 'sync.offline': 'Офлайн', 'sync.error': 'Збій синхронізації', 'sync.full': 'Завелика колекція', 'sync.day': 'Призупинено', 'sync.busy': 'Зберігаю…', 'sync.pending': 'Ще не синхронізовано', 'sync.ok': 'Синхронізовано',
    'sync.line.ok': 'Усе актуальне. Остання синхронізація о {time}.', 'sync.line.pending': 'Ще не синхронізовано.',
    'sync.line.offline': 'Немає зв’язку. Зміни тут у безпеці й синхронізуються, коли з’явиться інтернет.', 'sync.line.error': 'Остання синхронізація не вдалася. Буде ще одна спроба.',
    'sync.line.busy': 'Забагато збережень за короткий час. Решта незабаром синхронізується сама.',
    'sync.line.full': 'Твоя колекція завелика для синхронізації, тож нові зміни лишаються на цьому пристрої. Прибери кілька кудосів, щоб продовжити.',
    'sync.line.day': 'Синхронізація вичерпала денний ліміт. Зміни тут у безпеці й синхронізуються пізніше.', 'sync.line.new': 'З твоєї мережі сьогодні створено забагато колекцій. Спробуй завтра.',
    'sync.title': 'Синхронізуй свої пристрої', 'sync.intro': 'Та сама колекція на телефоні й комп’ютері. Без облікового запису: пристрої мають спільний таємний код, а колекція шифрується, перш ніж їх покинути.',
    'sync.turnOn': 'Увімкнути синхронізацію', 'sync.haveCode': 'Маю код',
    'sync.wasUnpaired': 'Інший пристрій від’єднав усі решту. Твої кудоси досі тут, але більше не синхронізуються. Щоб продовжити, під’єднай пристрій знову з новим кодом.', 'sync.isOn': 'Синхронізацію ввімкнено',
    'sync.space': 'Місце для синхронізації заповнене на {percent}%. На 100% нові зміни лишатимуться на цьому пристрої.', 'sync.saveCode': 'Збережи код у надійному місці.',
    'sync.saveCodeWhy': 'Якщо втратити всі пристрої й код, синхронізовану копію не відкриє ніхто, навіть ми.', 'sync.codeSaved': 'Код збережено', 'sync.pairOther': 'Під’єднати інший пристрій',
    'sync.pairOtherHint': 'Відскануй код його камерою або відкрий на ньому посилання. Кожен, хто має цей код, може бачити й змінювати твою колекцію.', 'sync.qr': 'QR-код для під’єднання', 'sync.copyPair': 'Копіювати посилання',
    'sync.pairCopied': 'Посилання скопійовано', 'sync.words': 'Показати словами', 'sync.wordsHint': 'Введи ці 24 слова на іншому пристрої, у цьому порядку.', 'sync.thisDevice': 'Цей пристрій', 'sync.now': 'Синхронізувати зараз',
    'sync.turnOff': 'Вимкнути тут', 'sync.turnedOff': 'Синхронізацію тут вимкнено. Твої кудоси лишаються.', 'sync.lost': 'Загубився пристрій?',
    'sync.lostHint': 'Від’єднання створює новий код. Інші пристрої збережуть свої кудоси, але не синхронізуватимуться, доки їх не під’єднати знову. Якщо два роки жоден пристрій не відкриє синхронізовану копію, її буде видалено.',
    'sync.unpair': 'Від’єднати всі пристрої', 'sync.unpairAsk': 'Від’єднати всі пристрої?', 'sync.unpairHint': 'Цей пристрій і далі синхронізуватиметься з новим кодом. Старий код перестане діяти, тож збережи новий.',
    'sync.othersOff': 'Інші пристрої від’єднано', 'sync.notUnpaired': 'Нічого не від’єднано.', 'sync.pair': 'Під’єднати', 'sync.pairTitle': 'Під’єднати цей пристрій',
    'sync.pairHint': 'Встав посилання з іншого пристрою або введи його 24 слова. Використовуй лише власний код: хто його має, бачить і цю колекцію.', 'sync.pairField': 'Посилання або 24 слова',
    'sync.pairMerge': 'Кудоси, які вже тут є, об’єднаються із синхронізованими. Нічого не видалиться.', 'sync.pairLeaves': 'Цей пристрій уже синхронізується з іншим кодом. Якщо під’єднати його з новим, він перестане синхронізуватися з теперішніми пристроями.', 'sync.badCode': 'Щось не так. Перевір посилання або написання й порядок слів.',
    'sync.noSuchCode': 'За цим кодом нічого не синхронізовано. Перевір його на іншому пристрої.', 'sync.paired': 'Під’єднано. Кудосів тут: {count}.', 'sync.cutOff': 'Цей пристрій від’єднано', 'sync.details': 'Докладніше',
    footer: 'Твоя колекція лишається в цьому браузері, якщо не ввімкнути синхронізацію, яка спершу її шифрує. Посилання несе свій кудос у собі. Нічого не відстежується.', donate: '💙💛 Задонатити «Повернись живим»', whyThanks: 'Kudos безкоштовний, а його код відкритий. Якщо він тебе порадував, задонать фонду «Повернись живим», який допомагає захисникам України.', source: 'Код', language: 'Мова',
    cantOpen: 'Цей кудос не відкривається', readFailed: 'Під час читання посилання щось пішло не так.', failed: 'Щось пішло не так.',
    'err.broken_link': 'Пошкоджене посилання.', 'err.too_big': 'Цей кудос завеликий.', 'err.broken_badge': 'Пошкоджений кудос.',
    'err.not_text': 'Поле «{field}» має бути текстом.', 'err.no_title': 'Кудосу потрібна назва.', 'err.too_long': 'Поле «{field}» довше за {max} символів.',
    'err.bad_icon': 'Іконка — це один емодзі або до двох літер.', 'err.bad_tier': 'Невідома рідкість «{tier}».', 'err.bad_date': 'Дата має виглядати як 2026, 2026-12 або 2026-12-13.',
    'err.bad_key_id': 'Пошкоджений ідентифікатор ключа.', 'err.link_too_long': 'Це посилання задовге.', 'err.newer_version': 'Цей кудос створено новішою версією сайту.',
    'err.unsigned': 'Цей кудос не підписаний, тож він не справжній.', 'err.unknown_key': 'Кудос підписано ключем, якого сайт не знає.',
    'err.no_crypto': 'Цей браузер поки не вміє перевіряти підписи. Спробуй актуальний Chrome, Firefox або Safari.', 'err.bad_signature': 'Підпис цього кудоса не підтверджено.',
  },
};

function detect() {
  const asked = typeof location !== 'undefined' && new URLSearchParams(location.search).get('lang');
  if (asked in LANGS) return asked;
  try {
    const saved = localStorage.getItem(STORE);
    if (saved in LANGS) return saved;
  } catch { /* storage blocked: fall through */ }
  for (const tag of (typeof navigator !== 'undefined' && navigator.languages) || []) {
    const base = tag.toLowerCase().split('-')[0];
    if (base in LANGS) return base;
  }
  return 'en';
}

let lang = detect();

export const getLang = () => lang;
export const locale = () => LOCALES[lang];

export function setLang(next) {
  if (!(next in LANGS)) return;
  lang = next;
  try { localStorage.setItem(STORE, next); } catch { /* per-viewer nicety only */ }
}

export function t(key, params = {}) {
  const text = STRINGS[lang][key] ?? STRINGS.en[key] ?? key;
  return text.replace(/\{(\w+)\}/g, (_, name) => params[name] ?? '');
}

export function formatDate(on) {
  if (!on) return '';
  const [y, m, d] = on.split('-').map(Number);
  if (!m) return String(y);
  const date = new Date(Date.UTC(y, m - 1, d || 1));
  const options = d ? { day: 'numeric', month: 'short', year: 'numeric' } : { month: 'short', year: 'numeric' };
  return new Intl.DateTimeFormat(locale(), { ...options, timeZone: 'UTC' }).format(date);
}

// The words of a badge that aren't in it: in the reader's language.
export const wordsFor = (badge) => ({
  label: t(`label.${badge.r}`),
  lang: locale(),
  date: formatDate(badge.on),
  tips: { to: badge.to && t('unlockedBy', { name: badge.to }), by: badge.by && t('fromStart', { name: badge.by }) },
});

// A BadgeError carries a code and params; show it in the current language.
export function errorText(error) {
  if (!error?.code) return t('failed');
  const params = { ...error.params };
  if (params.field) params.field = t(`field.${params.field}`);
  return t(`err.${error.code}`, params);
}

export function strings(code) {
  return STRINGS[code];
}

// The "Why?" text, paragraph by paragraph; **…** marks bold. English only for now: other languages fall back to it.
const WHY = {
  en: [
    'Kudos is for anyone having a hard time: low days, burnout, depression, or a plain "I did nothing this year" mood.',
    'Your brain has a habit of filing everything you\'ve done under "meh, not a big deal". A daily reminder of what you actually did helps push back: the big wins, the small ones, the ones you\'d never call achievements. Printed certificates never worked for me; my inner critic-accountant threw them out as "not real". A goofy game badge with a pun for a name and a shiny hexagon? Got right past him.',
    'So make some for yourself, keep them, and scroll through them on a grey day. Something like **Touch Grass** 🌿 (go for a walk while the couch was winning), **Inbox Hero** 📬 (answer the email you\'d been dodging for two weeks) or **Real Dinner** 🍳 (cook something instead of eating cereal over the sink).',
    'Or send one to somebody. Your friend, your significant other, your boss or a coworker. The one who finally fixed the office printer, answered the phone call they\'d been dreading all week, or kept the houseplant alive for a whole year. Let\'s spread a bit of happiness.',
  ],
};

// { lang, paragraphs }: the text in `code` if translated, else English.
export const why = (code = lang) => (WHY[code] ? { lang: code, paragraphs: WHY[code] } : { lang: 'en', paragraphs: WHY.en });
export const whyLangs = () => Object.keys(WHY);
