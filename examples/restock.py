"""Read a stock CSV from stdin and print a JSON purchase plan."""
import csv
import json
import sys
import urllib.request

def plan(stream,port):
    orders=[]
    for item in csv.DictReader(stream):
        values={key:int(item[key]) for key in ("stock","minimum")}
        if not all(0<=n<=2147483647 for n in values.values()):
            raise ValueError("Invalid inventory count")
        req=urllib.request.Request(f"http://127.0.0.1:{port}/api/restock",
            data=json.dumps(values).encode(),headers={"Content-Type":"application/json"})
        with urllib.request.urlopen(req,timeout=5) as response:
            quantity=json.load(response)["order"]
        if quantity:
            orders.append({"sku":item["sku"],"quantity":quantity})
    return orders

if __name__=="__main__":
    print(json.dumps(plan(sys.stdin,int(sys.argv[1]) if len(sys.argv)>1 else 8080)))
