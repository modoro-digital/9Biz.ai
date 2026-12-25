"""Optional offline check. Needs openapi-spec-validator and jsonschema (see README)."""
import json
from pathlib import Path
from openapi_spec_validator import validate
from jsonschema import Draft202012Validator as Validator
from jsonschema.exceptions import ValidationError

base=Path(__file__).resolve().parent


def get(name):
    return json.loads((base/name).read_text(encoding="utf-8"))


def deny(schema,value):
    try:
        Validator(schema).validate(value)
    except ValidationError:
        return
    raise AssertionError("unexpectedly valid test case")


def main():
    api=get("openapi.json")
    validate(api)
    components=api["components"]["schemas"]
    for key in ("local-create","local-result","event","control-frame"):
        schema=get(key+".schema.json")
        sample=get(key+".example.json")
        Validator.check_schema(schema)
        Validator(schema).validate(sample)
        deny(schema,{**sample,"elevation":True})
    out=get("local-result.schema.json")
    deny(out,{"status":403,"requestId":"wrong","workspaceId":"A","code":"FORBIDDEN"})
    deny(out,{**get("local-result.example.json"),"state":"provisioning"})
    deny(get("control-frame.schema.json"),{"v":1,"type":"sync.required","resourceId":"L1"})
    event=get("event.schema.json")
    assert {k:v for k,v in event.items() if k not in ("title","$schema")}==components["Change"]
    deny(event,{**get("event.example.json"),"type":"sync.required"})
    deny(components["InviteRequest"],{"role":"owner"})
    deny(components["InviteRequest"],{"role":"manager","sampleLeadId":"L1"})
    assert len(api["paths"])==11
    assert not any(any(x in p for x in ("/workspaces","/keys","/tunnel","/admin")) for p in api["paths"])
    n=0
    total=0
    for module in api["paths"].values():
        for method,v in module.items():
            n+=1
            headers={p["name"] for p in v.get("parameters",[]) if p["in"]=="header" and p["required"]}
            if method in {"post","delete"}:
                assert "Origin" in headers
                if v["security"]:
                    assert "X-CSRF-Token" in headers
            if "requestBody" in v:
                body=v["requestBody"]["content"]["application/json"]
                s=components[body["schema"]["$ref"].split("/")[-1]]
                Validator(s).validate(body["example"])
                if v["operationId"]=="acceptInvite":
                    for field in ("role","workspaceId","leadId"):
                        deny(s,{**body["example"],field:"owner"})
            for status,resp in v["responses"].items():
                cc=resp["headers"]["Cache-Control"]
                assert cc["required"] and cc["schema"]["const"]=="no-store"
                if "content" not in resp:
                    assert status=="204"
                    continue
                media=resp["content"]["application/json"]
                # Resolve local component references without opening any network connection.
                Validator({"components":api["components"],**media["schema"]}).validate(media["example"])
                total+=1
    assert n==12
    print("OK. OpenAPI 3.1,",n,"operations,",total,"JSON response examples and 4 standalone schemas.")


if __name__=="__main__":
    main()

