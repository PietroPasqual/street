(() => {
  const games = ['sf6', 'tekken8', 'ggst'];
  let saved = '';
  try {
    saved = (localStorage.getItem('hitconfirm:jogo') || '').trim();
  } catch {
    saved = '';
  }
  document.documentElement.dataset.game = games.includes(saved) ? saved : games[0];
})();
