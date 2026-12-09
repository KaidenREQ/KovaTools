(() => {
  const T = window.__TAURI__, inv = T.core.invoke;
  window.kova = {
    games: {
      list: f => inv('games_list', { force: !!f }), add: game => inv('games_add', { game }),
      addMany: list => inv('games_add_many', { list }), update: (id, patch) => inv('games_update', { id, patch }),
      remove: id => inv('games_remove', { id }), launch: id => inv('games_launch', { id }),
      achievements: id => inv('games_achievements', { id }), scanFolder: dir => inv('games_scan_folder', { dir }),
      inspect: path => inv('games_inspect', { path })
    },
    torrents: {
      add: input => inv('torrent_add', { input }), addFile: input => inv('torrent_add', { input }),
      list: () => inv('torrent_list'), pause: hash => inv('torrent_pause', { hash }),
      resume: hash => inv('torrent_resume', { hash }), remove: (hash, files) => inv('torrent_remove', { hash, files: !!files }),
      toLibrary: hash => inv('torrent_to_library', { hash })
    },
    settings: { get: () => inv('settings_get'), set: patch => inv('settings_set', { patch }) },
    pick: kind => inv('pick', { kind }),
    openExternal: url => inv('open_external', { url }),
    version: () => inv('app_version'),
    fileUrl: p => T.core.convertFileSrc(p),
    onGamesChanged: cb => T.event.listen('games-changed', () => cb()),
    onDrop: cb => T.event.listen('tauri://drag-drop', e => cb((e.payload && e.payload.paths) || []))
  };
})();
