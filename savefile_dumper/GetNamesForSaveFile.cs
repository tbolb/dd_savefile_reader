using UELib;
using UELib.Core;
using UELib.Services;
using UELib.Types;

LibServices.LogService = new SilentLogService();

UnrealConfig.VariableTypes = new Dictionary<string, Tuple<string, PropertyType>>
{
    // Common UE3 arrays - add more as you discover them
    ["Components"] = Tuple.Create("Engine.Actor.Components", PropertyType.ObjectProperty),
    ["Skins"] = Tuple.Create("Engine.Actor.Skins", PropertyType.ObjectProperty),
    ["AnimSets"] = Tuple.Create("Engine.SkeletalMeshComponent.AnimSets", PropertyType.ObjectProperty),
    ["InputLinks"] = Tuple.Create("Engine.SequenceOp.InputLinks", PropertyType.StructProperty),
    ["OutputLinks"] = Tuple.Create("Engine.SequenceOp.OutputLinks", PropertyType.StructProperty),
    ["VariableLinks"] = Tuple.Create("Engine.SequenceOp.VariableLinks", PropertyType.StructProperty),
    ["Targets"] = Tuple.Create("Engine.SequenceAction.Targets", PropertyType.ObjectProperty),
    ["Controls"] = Tuple.Create("XInterface.GUIComponent.Controls", PropertyType.ObjectProperty),
    ["Expressions"] = Tuple.Create("Engine.Material.Expressions", PropertyType.ObjectProperty),
    ["Modules"] = Tuple.Create("Engine.ParticleEmitter.Modules", PropertyType.ObjectProperty),
    ["Emitters"] = Tuple.Create("Engine.ParticleSystem.Emitters", PropertyType.ObjectProperty),
    ["InstanceParameters"] = Tuple.Create("Engine.ParticleSystemComponent.InstanceParameters", PropertyType.StructProperty),

    // Game-specific arrays
    ["PrimaryColorSets"] = Tuple.Create("UDKGame.HeroEquipment.PrimaryColorSets", PropertyType.StructProperty),
    ["SecondaryColorSets"] = Tuple.Create("UDKGame.HeroEquipment.SecondaryColorSets", PropertyType.StructProperty),
    ["RandomBaseNames"] = Tuple.Create("UDKGame.HeroEquipment.RandomBaseNames", PropertyType.StructProperty),
    ["MaxLevelRangeDifficultyArray"] = Tuple.Create("UDKGame.HeroEquipment.MaxLevelRangeDifficultyArray", PropertyType.StructProperty),
    ["QualityDescriptorNames"] = Tuple.Create("UDKGame.HeroEquipment.QualityDescriptorNames", PropertyType.StructProperty),
    ["LevelRequirementOverrides"] = Tuple.Create("UDKGame.HeroEquipment.LevelRequirementOverrides", PropertyType.StructProperty),

};

var keysWeWant = new List<string> {
    "EquipmentDescription",
    "EquipmentName",
    "UserEquipmentName",
    "UserForgerName"
};

var packageCache = new Dictionary<string, UnrealPackage>(StringComparer.OrdinalIgnoreCase);

UnrealPackage? LoadPackageByName(string packageName, string baseDirectory)
{
    if (packageCache.ContainsKey(packageName))
    {
        return packageCache[packageName];
    }

    // Try common extensions
    string[] extensions = { ".upk", ".u" };
    foreach (var ext in extensions)
    {
        string packagePath = Path.Combine(baseDirectory, packageName + ext);
        if (File.Exists(packagePath))
        {
            try
            {
                var pkg = UnrealLoader.LoadPackage(packagePath, System.IO.FileAccess.Read);
                pkg.InitializePackage();
                packageCache[packageName] = pkg;
                return pkg;
            }
            catch (Exception ex)
            {
            }
        }
    }

    return null;
}

// Helper: Find the package name from an import's outer chain
string? FindPackageNameFromImport(UObject importObj)
{
    // Walk up the outer chain until we find a package
    var current = importObj;
    while (current != null)
    {
        if (current.ImportTable != null)
        {
            var import = current.ImportTable;
            // If the outer is 0, this is a top-level import (the package itself)
            if (import.OuterIndex == 0)
            {
                return current.Name;
            }
        }
        current = current.Outer;
    }
    return null;
}

// Helper: Resolve the class definition for an object, even if it's imported
UClass? ResolveClass(UObject obj, string baseDirectory)
{
    // If the object itself is a UStruct, return it
    if (obj is UStruct structObj)
    {
        return structObj as UClass;
    }

    if (obj.Class == null)
    {
        return null;
    }

    // If the class is in this package (export), return it directly
    if (obj.Class.ExportTable != null)
    {
        obj.Class.Load();
        return obj.Class;
    }

    // Class is imported - need to resolve it from another package
    if (obj.Class.ImportTable != null)
    {
        string className = obj.Class.Name;

        // Find the package name by walking up the outer chain
        string? packageName = FindPackageNameFromImport(obj.Class);

        if (packageName != null)
        {

            // Load the package containing the class definition
            var pkg = LoadPackageByName(packageName, baseDirectory);
            if (pkg != null)
            {
                // Find the class in the loaded package
                var resolvedClass = pkg.FindObject<UClass>(className);
                if (resolvedClass != null)
                {
                    resolvedClass.Load();
                    return resolvedClass;
                }
                else
                {
                }
            }
        }
        else
        {
        }
    }

    return null;
}

void dumpObject(UObject obj, string baseDirectory) {
    if (obj == null) {
        return;
    }

    obj.Load();

    // Build a map of property names to their values
    // We'll fill this from multiple sources, with priority:
    // 1. Class Default (base values)
    // 2. Archetype (template values, override defaults)
    // 3. This object (instance values, override everything)
    var propertyMap = new Dictionary<string, string>();

    // STEP 1: Get class default properties (lowest priority)
    var resolvedClass = ResolveClass(obj, baseDirectory);
    if (resolvedClass != null)
    {
        // For UStruct/UClass, there's a Default object with default property values
        UObject? classDefault = null;

        if (resolvedClass is UStruct structClass)
        {
            classDefault = structClass.Default;
        }

        if (classDefault != null && classDefault != obj)
        {
            classDefault.Load();
            if (classDefault.Properties != null)
            {
                foreach (var prop in classDefault.Properties)
                {
                    try
                    {
                        string decompiled = prop.Decompile();
                        propertyMap[prop.Name] = decompiled;
                    }
                    catch (Exception ex)
                    {
                        propertyMap[prop.Name] = $"{prop.Name}=<error: {ex.Message}>";
                    }
                }
            }
        }
    }

    // STEP 2: Get archetype properties (medium priority, overrides class defaults)
    UObject? archetype = obj.Archetype;
    if (archetype != null && archetype != obj)
    {
        archetype.Load();
        if (archetype.Properties != null)
        {
            foreach (var prop in archetype.Properties)
            {
                try
                {
                    string decompiled = prop.Decompile();
                    propertyMap[prop.Name] = decompiled;
                }
                catch (Exception ex)
                {
                    propertyMap[prop.Name] = $"{prop.Name}=<error: {ex.Message}>";
                }
            }
        }
    }

    // STEP 3: Get this object's properties (highest priority, overrides everything)
    if (obj.Properties != null)
    {
        // First, let's see all the color set properties
        /*
        var colorProps = obj.Properties.Where(p => p.Name.Contains("ColorSets")).ToList();
        if (colorProps.Any())
        {
            Console.WriteLine($"[DEBUG] Found {colorProps.Count} color set properties:");
            foreach (var cp in colorProps)
            {
                Console.WriteLine($"  {cp.Name}[{cp.ArrayIndex}]: Type={cp.Type}, Size={cp.Size}, InnerTypeName='{cp.InnerTypeName}', StructName='{cp.StructName}'");
            }
            Console.WriteLine();
        }
        */

        foreach (var prop in obj.Properties)
        {
            string decompiled = prop.Decompile();
            propertyMap[prop.Name] = decompiled;
        }
    }


    // Sort and display
    foreach (var kvp in propertyMap.OrderBy(x => x.Key))
    {
        if (keysWeWant.Contains(kvp.Key)) {
            Console.WriteLine($"  {kvp.Value}");
        }
    }
}

var packagePath = @"/home/me/programming/dd_explore/unpacked/Startup_INT.upk";
var baseDirectory = Path.GetDirectoryName(packagePath) ?? "";

var package = UnrealLoader.LoadPackage(packagePath, System.IO.FileAccess.Read);
package.InitializePackage();

// Add the main package to the cache
packageCache[package.PackageName] = package;


foreach (var obj in package.Objects)
{
    if (obj.GetReferencePath().StartsWith("HeroEquipment")) {
        Console.WriteLine($"{obj.GetReferencePath()}");
        dumpObject(obj, baseDirectory);
        //return;
    }
}

class SilentLogService : ILogService
{
    public void Log(string text) { }
    public void Log(string format, params object[] arg) { }
    public void SilentException(Exception exception) { }
    public void SilentAssert(bool assert, string message) { }
}
