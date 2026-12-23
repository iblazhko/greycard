# Import into a library root

To import into a root other than the one used last, the user had to
walk the folder chooser to a place greycard already knows (issue 898).
Copy's **To** now has a **Folder** or **Root** switch beside its
heading, as **From** has its kinds. **Root** lists the library's
roots, each by its name, or by its path when another root has the same
name. Choosing a root sets the destination path and nothing else:
**Folders** and **Name** work under it as they do under a folder, and
the import itself, `--import`, Backup, and Add in place are unchanged.

**What is offered.** Archive roots are left out, because they are
where backups go, not where a card's frames land. With no root to
offer, **Root** stays in the switch, greyed out, with a tooltip that
says why. An offline root stays in the list: choosing it shows the
missing destination note, as an unplugged folder does, and Import
stays off.

**What is remembered.** The folder and the root are kept in the
settings separately, with the switch beside them, so an import into one
never overwrites the other. A root the user picked, or last imported
into, is the one **Root** shows. If that root has since been removed or
marked as an archive, the menu opens on **Folder** instead, so frames
never go to a root nobody chose.

**Which root comes first.** With no root picked or kept, **Root** shows
the first in the list. We tried starting on the root that holds the
**Folder** choice. A folder reached through a link has to be resolved
off the window's thread before it can be matched, and the check that
the destination exists then raced that resolution: it could pass for a
root other than the one shown. The first root is predictable, and a
single pick is remembered from then on.
