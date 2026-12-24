// Minimal stand-ins for the parts of AWB and Windows Forms that RegExTypoFix.cs refers to.
using System.Text;

namespace System.Windows.Forms
{
    public enum MessageBoxButtons { OK, YesNo }
    public enum MessageBoxIcon { Error }
    public enum DialogResult { None, Yes }

    // AWB reports list errors in message boxes; here they fail the run.
    public static class MessageBox
    {
        public static DialogResult Show(string text) => throw new Exception(text);
        public static DialogResult Show(string text, string caption, MessageBoxButtons buttons) => throw new Exception(text);
        public static DialogResult Show(string text, string caption, MessageBoxButtons buttons, MessageBoxIcon icon) => throw new Exception(text);
    }
}

namespace WikiFunctions
{
    public static class Variables
    {
        public static string RetfPath => "https://en.wikipedia.org/wiki/Wikipedia:AutoWikiBrowser/Typos";
        public static string LangCode => "en";
        public static string TypoSummaryTag => "";
        public static string GetPlainTextURL(string title) => throw new NotSupportedException();
    }

    public static class Tools
    {
        public static string TypoListPath = "";
        // The test downloads the list once, so both sides use the same revision.
        public static string GetHTML(string url, Encoding encoding) => File.ReadAllText(TypoListPath, encoding);
    }

    public static class ErrorHandler
    {
        public static void HandleException(Exception error) => throw new Exception("AWB error", error);
    }
}

namespace WikiFunctions.Background
{
    public delegate void BackgroundRequestComplete(BackgroundRequest request);

    public class BackgroundRequest
    {
        public BackgroundRequest(BackgroundRequestComplete complete) { }
        public void Execute(Action action) => throw new NotSupportedException();
    }
}

namespace WikiFunctions.Controls
{
    public class TypoStatsListViewItem { }
}

namespace WikiFunctions.Parse
{
    public static class FindandReplace
    {
        public static string Arrow => " → ";
    }

    // The test text is plain sentences, so there is no wiki markup to hide.
    public class HideText
    {
        public HideText(bool hideExternalLinks, bool leaveMetaHeadings, bool hideImages) { }
        public string HideMore(string text, bool hideOnlyTargetOfWikilink) => text;
        public string AddBackMore(string text) => text;
    }
}
