# Waiting room apostle picker

- Four seats use the full room width. The local apostle portrait or unselected placeholder opens an accessible modal.
- The modal keeps the existing roster, search, race and ownership filters, resonance selection and lock behavior. The list and details scroll independently, and confirmation stays visible. A room refresh carries the open picker and focused control forward. Escape and Close return focus to the trigger.
- Chromium at 568×320 and 1280×720 and WebKit at 667×375 verified room entry, the visible start control, 44 CSS px dialog targets, search, Escape, focus return and selection reflected on the seat.
- Production build, 518 client tests, the scoped spelling check and the 667×375 quick no-scroll run passed.
- Screenshots are in `D:/Trickcalmegamahjong/asset-work/room-picker-dialog-20261212/`. Physical devices and public deployment are outside this verification.
