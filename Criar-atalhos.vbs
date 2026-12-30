Option Explicit
Dim shell, fs, folder, exe, location, link
Set shell = CreateObject("WScript.Shell")
Set fs = CreateObject("Scripting.FileSystemObject")
folder = fs.GetParentFolderName(WScript.ScriptFullName)
exe = fs.BuildPath(folder, "voz-no-cursor.exe")
If Not fs.FileExists(exe) Then
    MsgBox "Extraia todos os arquivos do ZIP antes de criar os atalhos."
    WScript.Quit 1
End If
For Each location In Array("Desktop", "Programs")
    Set link = shell.CreateShortcut(fs.BuildPath(shell.SpecialFolders(location), "Voz no Cursor.lnk"))
    link.TargetPath = exe
    link.WorkingDirectory = folder
    link.Description = "Voz no Cursor"
    link.Save
Next
MsgBox "Atalhos criados. Para fixar na barra de tarefas, use o menu de contexto do atalho."
