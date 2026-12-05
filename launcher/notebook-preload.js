'use strict';
// Runs before a notebook's own program, in a world of its own, and gives the
// notebook nothing but this: the name its reader goes by, if the launcher was
// told one and the notebook has not been told another. (A notebook keeps that
// name in the storage of its address, and every notebook here has its own.)
try {
  const arg = process.argv.find((a) => a.startsWith('--kubushka-me='));
  const me = arg ? decodeURIComponent(arg.slice('--kubushka-me='.length)) : '';
  // (a notebook saved when the program was called Alea looks for it under that name)
  for (const key of ['kubushka.me', 'alea.me']) if (me && !localStorage.getItem(key)) localStorage.setItem(key, me);
} catch (_) { /* then the notebook asks for it itself */ }
