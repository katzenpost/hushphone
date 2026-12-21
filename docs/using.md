# Using hushphone

- **Start a group** with Create or join a group, then Start a new group. Only you see the name you give it.
- **Join someone's group** with Create or join a group, then Join someone's group. hushphone mints a voucher, over the mixnet or the mesh, and
  shows its code. Give the code to a member of the group over a channel you trust; when they add it with
  Add a member, you join. [vouchers.md](vouchers.md) walks through both sides with
  screenshots.
- **Talk** by holding the microphone button, or Space while it has focus; let go to send. Escape,
  or dragging away, cancels.
- **Emoji.** The smiley beside the paperclip opens the picker: a tab for each group, Recently
  used first, a search by name, and the hand that sets the skin tone. A press puts the emoji in
  your message at the cursor, and the picker stays open for more; press the smiley again to close
  it. A `:name:` shortcode, such as `:thumbs_up:` or `:red_heart:`, becomes its emoji as you type
  the closing colon: the name is Unicode's, in lower case with `_` for spaces. A message of one to
  three emoji alone is shown larger. Emoji are sent as plain text, so katzenqt and sloth get them
  as they get any other text. hushphone draws them with the system's colour emoji font: Android
  has one; on Linux it is usually installed (`fonts-noto-color-emoji` on Debian and Ubuntu,
  `noto-fonts-emoji` on Arch), and on FreeBSD `pkg install noto-emoji` adds it. Without one,
  emoji show as boxes or in black and white. Recently used is kept with your settings, sealed
  with the state, and goes with it in a wipe.
  ![The emoji picker open over a group, in Tokyo Night](emoji.png)
- **Audio only**, the speaker switch in a group's header, turns the group into a two-way radio:
  voice messages received from then on play by themselves, one at a time in the order they
  arrive, and you hold the big button to talk. A dot marks a voice message not yet played.
  Switching it off returns to the chat, text and audio.
- **Ping**, the bell in a group's header or Ctrl+P, plays a short tone on every member's device
  and shows who pinged; you hear a roger beep. One ping every 3 seconds at most. It is a few
  bytes, not a sound clip, so it suits slow links such as LoRa.
- **Files.** On Linux, hushphone touches one directory of yours, `~/hushphone`. To send a file,
  put it in `~/hushphone/send` first, then press the paperclip and pick it there. Save puts a
  received file in `~/hushphone/received`, never over another. On Android, the paperclip and
  Save open the system's document picker, which hands hushphone that one file.
- **Pictures** you send (PNG, JPEG or WebP over 20 KB) are made smaller first: at most 1600 pixels
  on the longest side, as a JPEG, turned upright, with transparency shown white and without their
  metadata (location, camera, time). hushphone shows both sizes, such as 286 KB → 54 KB, and
  Send original sends the file untouched. Animations are always sent as they are.
  ![Send a picture: 519 KB → 73 KB, with Send and Send original](send-picture.png)
- **Polls.** New poll, in a group's ⋯ menu, sends a question and its options, one to a line;
  with "Let members answer maybe", members answer yes, maybe or no to each option, otherwise yes
  or no. Tap an option to change your answer: yes, (maybe,) no, then none again. Every member sees
  the counts as they change, and Show who voted lists each member's answers. The member who made
  a poll can close it, and it then says what was chosen. Polls are katzenqt's: its members see
  and answer hushphone's polls, and hushphone shows theirs.
  ![Two polls: one open with four voters, one closed that allowed maybe](poll.png)
- **Marks** on your messages: a clock while queued, ✓ once written to the replicas, ✓✓ once a
  member has acknowledged reading them. A member acknowledges only in the next message they
  send, never on their own, so that nobody can post to a group and watch for a receipt to learn
  whether a member is online: a message shows as read once a member has said something since.
- **F10** hides the window's contents at once.
- **Theme** is Tokyo Night unless Settings chooses another: Catppuccin Mocha, Everforest dark,
  Gruvbox dark, Kanagawa, Nord, or hushphone's classic look, light, dark or as the system is. A
  theme applies as soon as it is chosen. Settings saved by an older version keep its light or dark;
  its "system" becomes Tokyo Night.
- **Wallpaper**, in Settings, shows behind the messages, and on the start screen and while joining
  a group. The theme's own is the default: Tokyo Night has a night photo of Tokyo Tower behind the
  messages and one of Kabukicho at night before a group is joined, the other themes their plain
  background. A wallpaper you choose shows in both places. You can also choose None (the plain
  background everywhere, in every theme), Diamonds (a faint pattern in the theme's colours), Tokyo
  at night (the Tokyo Tower photo, in any theme), or a picture of yours, filling the area or
  repeated. Choose a picture… lists the pictures in `~/hushphone/send` on Linux and opens the
  system's picker on Android. hushphone keeps a copy at most 1920 pixels on its longer side,
  without its metadata, sealed with your settings; your original is not touched. Names and notices
  over a wallpaper sit on solid shapes, as the messages do, so they stay readable. A kept picture
  that cannot be read leaves the plain background. The photos' credits are in
  [ui/wallpapers/CREDITS.md](../ui/wallpapers/CREDITS.md).
- **Screen security**, on Android, is off unless you turn it on in Settings; when on, hushphone's
  screens are hidden from screenshots, screen recordings and the recent-apps preview.
- **Emergency wipe**, in the + menu, opens a large button: hold it for 2 seconds, until the ring
  is full, and hushphone destroys the key that seals your groups, then the groups, messages,
  contacts, settings and attachments, and closes. Let go sooner and nothing happens. The next
  start says what was destroyed and how, then begins afresh. See the [security notes](SECURITY.md).
  ![Emergency wipe: the ring fills while the button is held](wipe.png)
  ![After a wipe: what was destroyed, and what the wipe does not cover](wiped.png)
