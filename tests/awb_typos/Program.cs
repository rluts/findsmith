// Usage: awb_typos <typo list file> <text file>. Prints the result as JSON.
using System.Text.Encodings.Web;
using System.Text.Json;
using WikiFunctions;
using WikiFunctions.Parse;

Tools.TypoListPath = args[0];
var typos = new RegExTypoFix(false);
if (!typos.TyposLoaded)
    throw new Exception("AWB did not load the typo list");

string text = typos.PerformTypoFixes(File.ReadAllText(args[1]), out _, out string summary, "Sample");
Console.OutputEncoding = new System.Text.UTF8Encoding(false);
Console.Out.Write(JsonSerializer.Serialize(new
{
    rules = typos.TypoCount,
    text,
    summary,
    stats = typos.GetStatistics().Select(s => new { find = s.Find, total = s.Total, self_matches = s.SelfMatches }),
}, new JsonSerializerOptions { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping }));
